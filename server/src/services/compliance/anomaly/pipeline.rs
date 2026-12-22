//! Staged anomaly-detection pipeline backed by PostgreSQL:
//! 1. Each unsupervised detector (`iforest`, `lof`, `autoencoder`) analyzes `feeder_master` data,
//!    clustered by `(academic_year, semester)`, and saves every scored entity to
//!    `compliance.anomaly_detector_scores` under its own `compliance.experiment_runs` record.
//! 2. Soft voting consumes those persisted detector scores from `compliance.anomaly_detector_scores`,
//!    computes weighted votes per `(academic_year, semester, entity_type)` cluster, and saves the
//!    results to `compliance.anomaly_soft_votes` (and optionally syncs flagged rows to
//!    `compliance.anomaly_events`).

use std::collections::{BTreeMap, HashMap};

use anyhow::{Result, bail};
use chrono::Utc;
use sea_orm::{
    ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, TransactionTrait,
};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{MIN_GROUP_ROWS, Severity, autoencoder, ensemble, features, iforest::IsolationForest, loaders, lof};
use crate::models::academic::general::reference::academic_years;
use crate::models::compliance::{anomaly_detector_score, anomaly_event, anomaly_soft_vote, experiment_run};
use crate::models::feeder::referensi::semester as feeder_semester;

/// Rows per INSERT; keeps each statement well below PostgreSQL's bind-parameter limit.
const INSERT_CHUNK: usize = 1000;

/// Which individual ML detector to run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DetectorKind {
    IForest,
    Lof,
    Autoencoder,
}

impl DetectorKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::IForest => "iforest",
            Self::Lof => "lof",
            Self::Autoencoder => "autoencoder",
        }
    }

    pub const fn experiment_kind(self) -> &'static str {
        match self {
            Self::IForest => "anomaly_iforest",
            Self::Lof => "anomaly_lof",
            Self::Autoencoder => "anomaly_autoencoder",
        }
    }

    pub const fn task_name(self) -> &'static str {
        match self {
            Self::IForest => "compliance:analyze-iforest",
            Self::Lof => "compliance:analyze-lof",
            Self::Autoencoder => "compliance:analyze-autoencoder",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::IForest => "Isolation Forest",
            Self::Lof => "Local Outlier Factor (LOF)",
            Self::Autoencoder => "Dense Autoencoder",
        }
    }
}

/// Configuration for running one individual detector analysis.
#[derive(Clone, Debug)]
pub struct DetectorConfig {
    pub epochs: usize,
    pub max_train_rows: usize,
    pub seed: u64,
    /// Optional filter to analyze only one academic year (e.g. `"2023"`).
    pub academic_year: Option<String>,
}

impl Default for DetectorConfig {
    fn default() -> Self {
        Self { epochs: 100, max_train_rows: 5_000, seed: 42, academic_year: None }
    }
}

/// Configuration for running soft voting over saved detector scores.
#[derive(Clone, Debug)]
pub struct SoftVoteConfig {
    /// Weights in order `[iforest, lof, autoencoder]`.
    pub weights: [f64; 3],
    /// Share of highest-scoring entities per `(academic_year, semester, entity_type)` cluster marked as flagged.
    pub top_fraction: f64,
    pub iforest_run_id: Option<Uuid>,
    pub lof_run_id: Option<Uuid>,
    pub autoencoder_run_id: Option<Uuid>,
    /// Optional filter to vote only on one academic year (e.g. `"2023"`).
    pub academic_year: Option<String>,
    /// Also persist flagged soft-vote rows into `compliance.anomaly_events` (`detector = "hybrid"`).
    pub sync_events: bool,
}

impl Default for SoftVoteConfig {
    fn default() -> Self {
        Self {
            weights: [1.0, 1.0, 1.0],
            top_fraction: 0.02,
            iforest_run_id: None,
            lof_run_id: None,
            autoencoder_run_id: None,
            academic_year: None,
            sync_events: false,
        }
    }
}

/// Maps FEEDER `id_semester` strings (e.g. `"20231"`) to `(academic_year, academic_year_id)`.
#[derive(Clone, Debug, Default)]
pub struct AcademicYearLookup {
    /// `feeder_name` (semester code) -> `(academic_years.id, academic_years.year.to_string())`
    by_feeder_name: HashMap<String, (Uuid, String)>,
    /// `feeder_referensi.semester.id_semester` -> `id_tahun_ajaran`
    by_feeder_semester: HashMap<String, String>,
}

impl AcademicYearLookup {
    pub async fn load(db: &DatabaseConnection) -> Result<Self> {
        let ay_rows = academic_years::Entity::find()
            .filter(academic_years::Column::DeletedAt.is_null())
            .all(db)
            .await?;
        let mut by_feeder_name = HashMap::new();
        for ay in ay_rows {
            if !ay.feeder_name.is_empty() {
                by_feeder_name.insert(ay.feeder_name, (ay.id, ay.year.to_string()));
            }
        }

        let sem_rows = feeder_semester::Entity::find()
            .filter(feeder_semester::Column::DeletedAt.is_null())
            .all(db)
            .await?;
        let mut by_feeder_semester = HashMap::new();
        for s in sem_rows {
            if let (Some(id_sem), Some(id_ta)) = (s.id_semester, s.id_tahun_ajaran) {
                let ta = id_ta.trim();
                if !id_sem.is_empty() && !ta.is_empty() {
                    by_feeder_semester.insert(id_sem, ta.to_owned());
                }
            }
        }

        Ok(Self { by_feeder_name, by_feeder_semester })
    }

    pub fn resolve(&self, semester: &str) -> (String, Option<Uuid>) {
        if let Some((id, year)) = self.by_feeder_name.get(semester) {
            return (year.clone(), Some(*id));
        }
        if let Some(ta) = self.by_feeder_semester.get(semester) {
            return (ta.clone(), None);
        }
        (fallback_academic_year(semester), None)
    }
}

fn fallback_academic_year(semester: &str) -> String {
    let trimmed = semester.trim();
    if trimmed.len() >= 4 && trimmed.as_bytes()[..4].iter().all(u8::is_ascii_digit) {
        trimmed[..4].to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// One scored entity produced by a single detector, ready to insert into `compliance.anomaly_detector_scores`.
#[derive(Clone, Debug)]
pub struct DetectorScoreRecord {
    pub academic_year_id: Option<Uuid>,
    pub academic_year: String,
    pub semester: String,
    pub entity_type: &'static str,
    pub entity_id: Uuid,
    pub detector: DetectorKind,
    pub raw_score: f64,
    pub percentile_rank: f64,
    pub features: Value,
}

/// Summary returned after running and persisting one detector analysis.
#[derive(Clone, Debug)]
pub struct DetectorRunSummary {
    pub run_id: Uuid,
    pub detector: DetectorKind,
    pub total_rows: usize,
    /// Row counts keyed by `(academic_year, entity_type)`.
    pub by_academic_year: BTreeMap<(String, String), usize>,
}

/// One soft-voted entity computed from saved detector scores, ready to insert into `compliance.anomaly_soft_votes`.
#[derive(Clone, Debug)]
pub struct SoftVoteRecord {
    pub academic_year_id: Option<Uuid>,
    pub academic_year: String,
    pub semester: String,
    pub entity_type: String,
    pub entity_id: Uuid,
    pub iforest_rank: Option<f64>,
    pub lof_rank: Option<f64>,
    pub autoencoder_rank: Option<f64>,
    pub vote_score: f64,
    pub severity: Severity,
    pub is_flagged: bool,
    pub features: Option<Value>,
}

/// Summary returned after running and persisting soft voting.
#[derive(Clone, Debug)]
pub struct SoftVoteRunSummary {
    pub run_id: Uuid,
    pub iforest_run_id: Option<Uuid>,
    pub lof_run_id: Option<Uuid>,
    pub autoencoder_run_id: Option<Uuid>,
    pub total_rows: usize,
    pub flagged_rows: usize,
    pub synced_events: usize,
    /// `(total, flagged)` counts keyed by `(academic_year, entity_type)`.
    pub by_academic_year: BTreeMap<(String, String), (usize, usize)>,
}

/// Runs one detector over a feature set, clustered by `(academic_year, semester)`.
pub fn score_feature_set(
    set: &features::FeatureSet,
    detector: DetectorKind,
    cfg: &DetectorConfig,
    ay_lookup: &AcademicYearLookup,
) -> Vec<DetectorScoreRecord> {
    let mut by_cluster: BTreeMap<(String, String), Vec<usize>> = BTreeMap::new();
    for (i, sem) in set.groups.iter().enumerate() {
        let (ay, _) = ay_lookup.resolve(sem);
        if cfg.academic_year.as_deref().is_some_and(|want| want != ay) {
            continue;
        }
        by_cluster.entry((ay, sem.clone())).or_default().push(i);
    }

    let mut out = Vec::new();
    for ((academic_year, semester), members) in by_cluster {
        if members.len() < MIN_GROUP_ROWS {
            continue;
        }
        let rows: Vec<Vec<f64>> = members.iter().map(|&i| set.rows[i].clone()).collect();
        let Some(raw_scores) = compute_detector_raw_scores(&rows, detector, cfg) else {
            continue;
        };
        let ranks = ensemble::percentile_rank(&raw_scores);
        let (_, academic_year_id) = ay_lookup.resolve(&semester);

        for (k, &idx) in members.iter().enumerate() {
            let feat_map: serde_json::Map<String, Value> = set
                .names
                .iter()
                .zip(&set.rows[idx])
                .map(|(n, v)| ((*n).to_owned(), Value::from(*v)))
                .collect();
            out.push(DetectorScoreRecord {
                academic_year_id,
                academic_year: academic_year.clone(),
                semester: semester.clone(),
                entity_type: set.entity_type,
                entity_id: set.ids[idx],
                detector,
                raw_score: raw_scores[k],
                percentile_rank: ranks[k],
                features: Value::Object(feat_map),
            });
        }
    }
    out
}

fn compute_detector_raw_scores(rows: &[Vec<f64>], detector: DetectorKind, cfg: &DetectorConfig) -> Option<Vec<f64>> {
    match detector {
        DetectorKind::IForest => {
            let forest = IsolationForest::fit(rows, 100, 256, cfg.seed);
            Some(rows.iter().map(|r| forest.score(r)).collect())
        }
        DetectorKind::Lof => {
            let z = features::zscore(rows);
            Some(lof::scores(&z, 20.min(rows.len() - 1)))
        }
        DetectorKind::Autoencoder => {
            let model = autoencoder::Autoencoder::fit(rows, cfg.epochs, 0.01, cfg.max_train_rows, cfg.seed)?;
            Some(model.errors(rows))
        }
    }
}

/// Loads `feeder_master` features, runs one detector, and persists every scored row into
/// `compliance.anomaly_detector_scores` linked to a new `compliance.experiment_runs` row.
pub async fn run_and_save_detector(
    db: &DatabaseConnection,
    detector: DetectorKind,
    cfg: &DetectorConfig,
) -> Result<DetectorRunSummary> {
    let started = Utc::now().naive_utc();
    let loads = loaders::lecturer_loads(db).await?;
    let classes = loaders::class_enrolments(db).await?;
    let student_terms = loaders::student_terms(db).await?;
    let ay_lookup = AcademicYearLookup::load(db).await?;

    let mut records = score_feature_set(&features::lecturers(&loads), detector, cfg, &ay_lookup);
    records.extend(score_feature_set(&features::classes(&classes), detector, cfg, &ay_lookup));
    records.extend(score_feature_set(&features::student_terms(&student_terms), detector, cfg, &ay_lookup));

    let run_id = Uuid::now_v7();
    let finished = Utc::now().naive_utc();
    let txn = db.begin().await?;
    experiment_run::Entity::insert(experiment_run::ActiveModel {
        id: Set(run_id),
        name: Set(format!("{} {}", detector.as_str(), started.format("%Y-%m-%d %H:%M"))),
        kind: Set(detector.experiment_kind().to_owned()),
        model_version: Set(Some(detector.as_str().to_owned())),
        seed: Set(Some(i64::try_from(cfg.seed).unwrap_or(0))),
        config: Set(json!({
            "detector": detector.as_str(),
            "epochs": cfg.epochs,
            "max_train_rows": cfg.max_train_rows,
            "academic_year": cfg.academic_year,
        })),
        started_at: Set(Some(started)),
        finished_at: Set(Some(finished)),
        status: Set("done".to_owned()),
        created_at: Set(Some(started)),
        updated_at: Set(Some(finished)),
        deleted_at: Set(None),
        sync_at: Set(None),
        created_by: Set(None),
        updated_by: Set(None),
    })
    .exec(&txn)
    .await?;

    for batch in records.chunks(INSERT_CHUNK) {
        let rows = batch.iter().map(|r| anomaly_detector_score::ActiveModel {
            id: Set(Uuid::now_v7()),
            run_id: Set(run_id),
            academic_year_id: Set(r.academic_year_id),
            academic_year: Set(r.academic_year.clone()),
            semester: Set(r.semester.clone()),
            entity_type: Set(r.entity_type.to_owned()),
            entity_id: Set(r.entity_id),
            detector: Set(r.detector.as_str().to_owned()),
            raw_score: Set(r.raw_score),
            percentile_rank: Set(r.percentile_rank),
            features: Set(Some(r.features.clone())),
            created_at: Set(Some(finished)),
            updated_at: Set(Some(finished)),
            deleted_at: Set(None),
            sync_at: Set(None),
            created_by: Set(None),
            updated_by: Set(None),
        });
        anomaly_detector_score::Entity::insert_many(rows).exec(&txn).await?;
    }
    txn.commit().await?;

    let mut by_academic_year: BTreeMap<(String, String), usize> = BTreeMap::new();
    for r in &records {
        *by_academic_year.entry((r.academic_year.clone(), r.entity_type.to_owned())).or_default() += 1;
    }

    Ok(DetectorRunSummary { run_id, detector, total_rows: records.len(), by_academic_year })
}

/// Computes soft-voting results from saved `anomaly_detector_scores` rows, clustered by
/// `(academic_year, semester, entity_type)`.
pub fn compute_soft_votes(
    scores: &[anomaly_detector_score::Model],
    weights: [f64; 3],
    top_fraction: f64,
) -> Vec<SoftVoteRecord> {
    #[derive(Default)]
    struct Acc {
        academic_year_id: Option<Uuid>,
        iforest_rank: Option<f64>,
        lof_rank: Option<f64>,
        autoencoder_rank: Option<f64>,
        features: Option<Value>,
    }

    // Group by cluster (academic_year, semester, entity_type) -> entity_id -> detector ranks
    let mut clusters: BTreeMap<(String, String, String), BTreeMap<Uuid, Acc>> = BTreeMap::new();
    for s in scores {
        let entry = clusters
            .entry((s.academic_year.clone(), s.semester.clone(), s.entity_type.clone()))
            .or_default()
            .entry(s.entity_id)
            .or_default();
        if entry.academic_year_id.is_none() {
            entry.academic_year_id = s.academic_year_id;
        }
        if entry.features.is_none() {
            entry.features = s.features.clone();
        }
        match s.detector.as_str() {
            "iforest" => entry.iforest_rank = Some(s.percentile_rank),
            "lof" => entry.lof_rank = Some(s.percentile_rank),
            "autoencoder" => entry.autoencoder_rank = Some(s.percentile_rank),
            _ => {}
        }
    }

    let mut out = Vec::new();
    for ((academic_year, semester, entity_type), entities) in clusters {
        let mut cluster_rows: Vec<SoftVoteRecord> = entities
            .into_iter()
            .map(|(entity_id, acc)| {
                let mut parts: Vec<(f64, [f64; 1])> = Vec::with_capacity(3);
                if let Some(r) = acc.iforest_rank {
                    parts.push((weights[0], [r]));
                }
                if let Some(r) = acc.lof_rank {
                    parts.push((weights[1], [r]));
                }
                if let Some(r) = acc.autoencoder_rank {
                    parts.push((weights[2], [r]));
                }
                let slices: Vec<(f64, &[f64])> = parts.iter().map(|(w, v)| (*w, v.as_slice())).collect();
                let vote_score = ensemble::soft_vote(&slices).first().copied().unwrap_or(0.0);

                SoftVoteRecord {
                    academic_year_id: acc.academic_year_id,
                    academic_year: academic_year.clone(),
                    semester: semester.clone(),
                    entity_type: entity_type.clone(),
                    entity_id,
                    iforest_rank: acc.iforest_rank,
                    lof_rank: acc.lof_rank,
                    autoencoder_rank: acc.autoencoder_rank,
                    vote_score,
                    severity: Severity::from_rank(vote_score),
                    is_flagged: false,
                    features: acc.features,
                }
            })
            .collect();

        cluster_rows.sort_by(|a, b| b.vote_score.total_cmp(&a.vote_score).then_with(|| a.entity_id.cmp(&b.entity_id)));
        let take = ((cluster_rows.len() as f64) * top_fraction.clamp(0.0, 1.0)).ceil() as usize;
        for row in cluster_rows.iter_mut().take(take) {
            row.is_flagged = true;
        }
        out.extend(cluster_rows);
    }
    out
}

async fn latest_detector_run(db: &DatabaseConnection, detector: DetectorKind) -> Result<Option<Uuid>> {
    let row = experiment_run::Entity::find()
        .filter(experiment_run::Column::Kind.eq(detector.experiment_kind()))
        .filter(experiment_run::Column::Status.eq("done"))
        .filter(experiment_run::Column::DeletedAt.is_null())
        .order_by_desc(experiment_run::Column::CreatedAt)
        .order_by_desc(experiment_run::Column::Id)
        .one(db)
        .await?;
    Ok(row.map(|r| r.id))
}

async fn resolve_run_id(
    db: &DatabaseConnection,
    explicit: Option<Uuid>,
    detector: DetectorKind,
    weight: f64,
) -> Result<Option<Uuid>> {
    if let Some(id) = explicit {
        return Ok(Some(id));
    }
    let found = latest_detector_run(db, detector).await?;
    if found.is_none() && weight > 0.0 {
        bail!(
            "No completed {} run found in compliance.experiment_runs (run `{}` first, or set its weight to 0)",
            detector.label(),
            detector.task_name()
        );
    }
    Ok(found)
}

/// Consumes persisted detector scores from `compliance.anomaly_detector_scores`, runs soft voting
/// per `(academic_year, semester, entity_type)` cluster, and saves the results into
/// `compliance.anomaly_soft_votes` (and optionally flagged rows into `compliance.anomaly_events`).
pub async fn run_and_save_soft_voting(db: &DatabaseConnection, cfg: &SoftVoteConfig) -> Result<SoftVoteRunSummary> {
    let started = Utc::now().naive_utc();
    let iforest_run_id = resolve_run_id(db, cfg.iforest_run_id, DetectorKind::IForest, cfg.weights[0]).await?;
    let lof_run_id = resolve_run_id(db, cfg.lof_run_id, DetectorKind::Lof, cfg.weights[1]).await?;
    let autoencoder_run_id = resolve_run_id(db, cfg.autoencoder_run_id, DetectorKind::Autoencoder, cfg.weights[2]).await?;

    let source_run_ids: Vec<Uuid> = [iforest_run_id, lof_run_id, autoencoder_run_id].into_iter().flatten().collect();
    if source_run_ids.is_empty() {
        bail!("At least one detector run must be available with a positive weight");
    }

    let mut query = anomaly_detector_score::Entity::find()
        .filter(anomaly_detector_score::Column::RunId.is_in(source_run_ids))
        .filter(anomaly_detector_score::Column::DeletedAt.is_null());
    if let Some(ay) = &cfg.academic_year {
        query = query.filter(anomaly_detector_score::Column::AcademicYear.eq(ay.clone()));
    }
    let saved_scores = query.all(db).await?;
    if saved_scores.is_empty() {
        bail!("No detector scores found in compliance.anomaly_detector_scores for the selected runs/filters");
    }

    let votes = compute_soft_votes(&saved_scores, cfg.weights, cfg.top_fraction);
    let weights_json = json!({
        "iforest": cfg.weights[0],
        "lof": cfg.weights[1],
        "autoencoder": cfg.weights[2],
    });

    let run_id = Uuid::now_v7();
    let finished = Utc::now().naive_utc();
    let txn = db.begin().await?;
    experiment_run::Entity::insert(experiment_run::ActiveModel {
        id: Set(run_id),
        name: Set(format!("soft_voting {}", started.format("%Y-%m-%d %H:%M"))),
        kind: Set("anomaly_soft_voting".to_owned()),
        model_version: Set(Some("soft_vote(iforest, lof, autoencoder)".to_owned())),
        seed: Set(None),
        config: Set(json!({
            "weights": cfg.weights,
            "top_fraction": cfg.top_fraction,
            "academic_year": cfg.academic_year,
            "iforest_run_id": iforest_run_id,
            "lof_run_id": lof_run_id,
            "autoencoder_run_id": autoencoder_run_id,
            "sync_events": cfg.sync_events,
        })),
        started_at: Set(Some(started)),
        finished_at: Set(Some(finished)),
        status: Set("done".to_owned()),
        created_at: Set(Some(started)),
        updated_at: Set(Some(finished)),
        deleted_at: Set(None),
        sync_at: Set(None),
        created_by: Set(None),
        updated_by: Set(None),
    })
    .exec(&txn)
    .await?;

    for batch in votes.chunks(INSERT_CHUNK) {
        let rows = batch.iter().map(|v| anomaly_soft_vote::ActiveModel {
            id: Set(Uuid::now_v7()),
            run_id: Set(run_id),
            iforest_run_id: Set(iforest_run_id),
            lof_run_id: Set(lof_run_id),
            autoencoder_run_id: Set(autoencoder_run_id),
            academic_year_id: Set(v.academic_year_id),
            academic_year: Set(v.academic_year.clone()),
            semester: Set(v.semester.clone()),
            entity_type: Set(v.entity_type.clone()),
            entity_id: Set(v.entity_id),
            iforest_rank: Set(v.iforest_rank),
            lof_rank: Set(v.lof_rank),
            autoencoder_rank: Set(v.autoencoder_rank),
            vote_score: Set(v.vote_score),
            severity: Set(v.severity.as_str().to_owned()),
            is_flagged: Set(v.is_flagged),
            features: Set(v.features.clone()),
            weights: Set(weights_json.clone()),
            created_at: Set(Some(finished)),
            updated_at: Set(Some(finished)),
            deleted_at: Set(None),
            sync_at: Set(None),
            created_by: Set(None),
            updated_by: Set(None),
        });
        anomaly_soft_vote::Entity::insert_many(rows).exec(&txn).await?;
    }

    let mut synced_events = 0usize;
    if cfg.sync_events {
        let flagged: Vec<&SoftVoteRecord> = votes.iter().filter(|v| v.is_flagged).collect();
        for batch in flagged.chunks(INSERT_CHUNK) {
            let rows = batch.iter().map(|v| anomaly_event::ActiveModel {
                id: Set(Uuid::now_v7()),
                entity_type: Set(v.entity_type.clone()),
                entity_id: Set(v.entity_id),
                detector: Set("hybrid".to_owned()),
                rule_code: Set(None),
                score: Set(v.vote_score),
                severity: Set(v.severity.as_str().to_owned()),
                evidence: Set(Some(json!({
                    "academic_year": v.academic_year,
                    "academic_year_id": v.academic_year_id,
                    "semester": v.semester,
                    "features": v.features,
                    "scores": {
                        "iforest": v.iforest_rank,
                        "lof": v.lof_rank,
                        "autoencoder": v.autoencoder_rank,
                    },
                    "source_runs": {
                        "iforest": iforest_run_id,
                        "lof": lof_run_id,
                        "autoencoder": autoencoder_run_id,
                    },
                }))),
                regulation_chunk_id: Set(None),
                run_id: Set(Some(run_id)),
                created_at: Set(Some(finished)),
                updated_at: Set(Some(finished)),
                deleted_at: Set(None),
                sync_at: Set(None),
                created_by: Set(None),
                updated_by: Set(None),
            });
            anomaly_event::Entity::insert_many(rows).exec(&txn).await?;
        }
        synced_events = flagged.len();
    }

    txn.commit().await?;

    let mut flagged_rows = 0usize;
    let mut by_academic_year: BTreeMap<(String, String), (usize, usize)> = BTreeMap::new();
    for v in &votes {
        let counts = by_academic_year.entry((v.academic_year.clone(), v.entity_type.clone())).or_default();
        counts.0 += 1;
        if v.is_flagged {
            counts.1 += 1;
            flagged_rows += 1;
        }
    }

    Ok(SoftVoteRunSummary {
        run_id,
        iforest_run_id,
        lof_run_id,
        autoencoder_run_id,
        total_rows: votes.len(),
        flagged_rows,
        synced_events,
        by_academic_year,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::compliance::anomaly::LecturerLoad;

    fn load(id: u128, semester: &str, credits: f64, classes: u32) -> LecturerLoad {
        LecturerLoad { lecturer_id: Uuid::from_u128(id), semester: semester.into(), credits, classes }
    }

    fn to_model(r: DetectorScoreRecord, run_id: Uuid) -> anomaly_detector_score::Model {
        anomaly_detector_score::Model {
            id: Uuid::new_v4(),
            run_id,
            academic_year_id: r.academic_year_id,
            academic_year: r.academic_year,
            semester: r.semester,
            entity_type: r.entity_type.to_owned(),
            entity_id: r.entity_id,
            detector: r.detector.as_str().to_owned(),
            raw_score: r.raw_score,
            percentile_rank: r.percentile_rank,
            features: Some(r.features),
            created_at: None,
            updated_at: None,
            deleted_at: None,
            sync_at: None,
            created_by: None,
            updated_by: None,
        }
    }

    #[test]
    fn fallback_academic_year_extracts_four_digit_year() {
        assert_eq!(fallback_academic_year("20231"), "2023");
        assert_eq!(fallback_academic_year("20242"), "2024");
        assert_eq!(fallback_academic_year("custom"), "custom");
    }

    #[test]
    fn staged_detectors_feed_soft_voting_clustered_by_academic_year() {
        let mut loads: Vec<LecturerLoad> = (1..=30).map(|i| load(i, "20231", 8.0 + (i % 4) as f64, 3 + (i % 2) as u32)).collect();
        let outlier_id = Uuid::from_u128(999);
        loads.push(LecturerLoad { lecturer_id: outlier_id, semester: "20231".into(), credits: 28.0, classes: 12 });
        loads.extend((101..=125).map(|i| load(i, "20241", 8.0 + (i % 4) as f64, 3 + (i % 2) as u32)));

        let fs = features::lecturers(&loads);
        let ay_2023_id = Uuid::from_u128(20231);
        let lookup = AcademicYearLookup {
            by_feeder_name: HashMap::from([("20231".to_owned(), (ay_2023_id, "2023".to_owned()))]),
            by_feeder_semester: HashMap::new(),
        };
        let cfg = DetectorConfig { epochs: 40, ..DetectorConfig::default() };

        let mut saved = Vec::new();
        for detector in [DetectorKind::IForest, DetectorKind::Lof, DetectorKind::Autoencoder] {
            let run_id = Uuid::new_v4();
            let recs = score_feature_set(&fs, detector, &cfg, &lookup);
            assert_eq!(recs.len(), loads.len());
            assert!(recs.iter().filter(|r| r.semester == "20231").all(|r| r.academic_year == "2023" && r.academic_year_id == Some(ay_2023_id)));
            assert!(recs.iter().filter(|r| r.semester == "20241").all(|r| r.academic_year == "2024" && r.academic_year_id.is_none()));
            saved.extend(recs.into_iter().map(|r| to_model(r, run_id)));
        }

        let votes = compute_soft_votes(&saved, [1.0, 1.0, 1.0], 0.05);
        assert_eq!(votes.len(), loads.len());

        let outlier_vote = votes.iter().find(|v| v.entity_id == outlier_id).expect("outlier present");
        assert_eq!(outlier_vote.academic_year, "2023");
        assert_eq!(outlier_vote.academic_year_id, Some(ay_2023_id));
        assert!(outlier_vote.iforest_rank.is_some());
        assert!(outlier_vote.lof_rank.is_some());
        assert!(outlier_vote.autoencoder_rank.is_some());
        assert!(outlier_vote.is_flagged);
        assert!(outlier_vote.vote_score > 0.9);
    }

    #[test]
    fn academic_year_filter_limits_scored_clusters() {
        let mut loads: Vec<LecturerLoad> = (1..=25).map(|i| load(i, "20231", 8.0 + (i % 3) as f64, 3)).collect();
        loads.extend((101..=125).map(|i| load(i, "20241", 8.0 + (i % 3) as f64, 3)));
        let fs = features::lecturers(&loads);
        let cfg = DetectorConfig { academic_year: Some("2024".to_owned()), ..DetectorConfig::default() };

        let recs = score_feature_set(&fs, DetectorKind::IForest, &cfg, &AcademicYearLookup::default());
        assert_eq!(recs.len(), 25);
        assert!(recs.iter().all(|r| r.academic_year == "2024"));
    }

    #[test]
    fn soft_voting_renormalizes_when_a_detector_is_missing() {
        let mk = |detector: &str, rank: f64| anomaly_detector_score::Model {
            id: Uuid::new_v4(),
            run_id: Uuid::new_v4(),
            academic_year_id: None,
            academic_year: "2023".into(),
            semester: "20231".into(),
            entity_type: "lecturer".into(),
            entity_id: Uuid::from_u128(1),
            detector: detector.into(),
            raw_score: rank,
            percentile_rank: rank,
            features: None,
            created_at: None,
            updated_at: None,
            deleted_at: None,
            sync_at: None,
            created_by: None,
            updated_by: None,
        };
        let votes = compute_soft_votes(&[mk("iforest", 0.8), mk("lof", 0.4)], [1.0, 1.0, 1.0], 0.5);
        assert_eq!(votes.len(), 1);
        assert!((votes[0].vote_score - 0.6).abs() < 1e-12);
        assert!(votes[0].autoencoder_rank.is_none());
    }
}
