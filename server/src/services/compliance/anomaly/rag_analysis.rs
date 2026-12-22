//! RAG-based descriptive analysis of persisted soft-voting results (`compliance.anomaly_soft_votes`).
//!
//! For each `(academic_year, entity_type)` group of a soft-voting run:
//! 1. Aggregates statistics across semesters, severity bands, detector ranks, numeric features,
//!    and top flagged entities.
//! 2. Retrieves relevant Indonesian higher-education regulations from `ai.chunks` via hybrid RAG.
//! 3. Prompts the local LLM (`LlmService`) to produce a descriptive explanation in Indonesian,
//!    citing retrieved regulation sources when available.
//! 4. Persists the explanation, stats, query, and citations into `compliance.anomaly_rag_analyses`
//!    under a new `compliance.experiment_runs` record (`kind = "anomaly_rag"`).

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Result, bail};
use chrono::Utc;
use sea_orm::{ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, TransactionTrait};
use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::controllers::preference::application::apply_backend_preference;
use crate::models::compliance::{anomaly_rag_analysis, anomaly_soft_vote, experiment_run};
use crate::services::ai::generation::{GenParams, LlmKind, LlmService};
use crate::services::compliance::rag::Hit;
use crate::services::compliance::rag::retrieve::{self, Options as RetrievalOptions, SearchMode};

/// Characters of each retrieved regulation chunk placed into the prompt.
const DEFAULT_BODY_CHARS: usize = 700;

/// Configuration for running RAG analysis over saved soft-voting results.
#[derive(Clone, Debug)]
pub struct RagAnalysisConfig {
    /// Specific soft-voting run ID; `None` selects the latest completed `anomaly_soft_voting` run.
    pub soft_vote_run_id: Option<Uuid>,
    /// Optional filter to analyze only one academic year (e.g. `"2023"`).
    pub academic_year: Option<String>,
    /// Local LLM model used to generate descriptive explanations.
    pub model: LlmKind,
    /// Number of regulation chunks retrieved per `(academic_year, entity_type)` group.
    pub top_k: usize,
    /// Include revoked regulations during retrieval.
    pub include_revoked: bool,
    /// Number of top flagged entities included in the summary stats and prompt.
    pub max_samples: usize,
    /// Generation parameters passed to `LlmService`.
    pub gen_params: GenParams,
}

impl Default for RagAnalysisConfig {
    fn default() -> Self {
        Self {
            soft_vote_run_id: None,
            academic_year: None,
            model: LlmKind::default(),
            top_k: 3,
            include_revoked: false,
            max_samples: 5,
            gen_params: GenParams { temperature: 0.2, top_p: 0.9, max_new_tokens: 512 },
        }
    }
}

/// Aggregated statistics for one `(academic_year, entity_type)` group of soft votes.
#[derive(Clone, Debug)]
pub struct GroupSummary {
    pub academic_year: String,
    pub entity_type: String,
    pub semesters: Vec<String>,
    pub total_scored: usize,
    pub flagged_count: usize,
    pub high_severity_count: usize,
    pub medium_severity_count: usize,
    pub low_severity_count: usize,
    pub vote_score_mean: f64,
    pub vote_score_max: f64,
    pub flagged_vote_score_min: Option<f64>,
    pub flagged_vote_score_mean: Option<f64>,
    pub iforest_rank_mean_flagged: Option<f64>,
    pub lof_rank_mean_flagged: Option<f64>,
    pub autoencoder_rank_mean_flagged: Option<f64>,
    pub per_semester: BTreeMap<String, (usize, usize)>,
    pub feature_means_all: BTreeMap<String, f64>,
    pub feature_means_flagged: BTreeMap<String, f64>,
    pub top_flagged: Vec<Value>,
}

impl GroupSummary {
    pub fn to_json(&self) -> Value {
        let per_semester: Map<String, Value> = self
            .per_semester
            .iter()
            .map(|(sem, (total, flagged))| (sem.clone(), json!({ "total": total, "flagged": flagged })))
            .collect();
        json!({
            "vote_score_mean": round4(self.vote_score_mean),
            "vote_score_max": round4(self.vote_score_max),
            "flagged_vote_score_min": self.flagged_vote_score_min.map(round4),
            "flagged_vote_score_mean": self.flagged_vote_score_mean.map(round4),
            "detectors": {
                "iforest_rank_mean_flagged": self.iforest_rank_mean_flagged.map(round4),
                "lof_rank_mean_flagged": self.lof_rank_mean_flagged.map(round4),
                "autoencoder_rank_mean_flagged": self.autoencoder_rank_mean_flagged.map(round4),
            },
            "per_semester": per_semester,
            "feature_means_all": round_map(&self.feature_means_all),
            "feature_means_flagged": round_map(&self.feature_means_flagged),
            "top_flagged": self.top_flagged,
        })
    }
}

/// Summary row returned after persisting RAG analyses.
#[derive(Clone, Debug)]
pub struct RagAnalysisItemSummary {
    pub academic_year: String,
    pub entity_type: String,
    pub total_scored: usize,
    pub flagged_count: usize,
    pub citation_count: usize,
    pub new_tokens: usize,
    pub generation_ms: u128,
}

/// Overall summary returned by [`run_and_save_rag_analysis`].
#[derive(Clone, Debug)]
pub struct RagAnalysisRunSummary {
    pub run_id: Uuid,
    pub soft_vote_run_id: Uuid,
    pub model: LlmKind,
    pub items: Vec<RagAnalysisItemSummary>,
}

fn round4(v: f64) -> f64 {
    (v * 10_000.0).round() / 10_000.0
}

fn round_map(map: &BTreeMap<String, f64>) -> Map<String, Value> {
    map.iter().map(|(k, v)| (k.clone(), json!(round4(*v)))).collect()
}

fn mean(values: impl Iterator<Item = f64>) -> Option<f64> {
    let mut sum = 0.0;
    let mut count = 0usize;
    for v in values {
        if v.is_finite() {
            sum += v;
            count += 1;
        }
    }
    (count > 0).then(|| sum / count as f64)
}

fn feature_means(rows: &[&anomaly_soft_vote::Model]) -> BTreeMap<String, f64> {
    let mut sums: BTreeMap<String, (f64, usize)> = BTreeMap::new();
    for r in rows {
        if let Some(Value::Object(obj)) = &r.features {
            for (k, v) in obj {
                if let Some(n) = v.as_f64().filter(|n| n.is_finite()) {
                    let slot = sums.entry(k.clone()).or_insert((0.0, 0));
                    slot.0 += n;
                    slot.1 += 1;
                }
            }
        }
    }
    sums.into_iter().map(|(k, (s, c))| (k, s / c as f64)).collect()
}

fn entity_label(entity_type: &str) -> &str {
    match entity_type {
        "lecturer" => "dosen",
        "class" => "kelas kuliah",
        "student" => "mahasiswa",
        other => other,
    }
}

/// Regulation retrieval query matched to each anomaly entity type.
pub fn retrieval_query_for(entity_type: &str) -> &'static str {
    match entity_type {
        "lecturer" => "beban mengajar dosen SKS per semester rasio dosen mahasiswa tugas kewajiban dosen",
        "class" => "daya tampung jumlah mahasiswa kelas kuliah rasio dosen mahasiswa standar pembelajaran",
        "student" => "masa studi mahasiswa beban belajar SKS IPK IPS evaluasi hasil studi akademik",
        _ => "standar nasional pendidikan tinggi kepatuhan data akademik mahasiswa dosen kelas",
    }
}

/// Groups soft-vote rows by `(academic_year, entity_type)` and computes descriptive summary statistics.
pub fn summarize_groups(rows: &[anomaly_soft_vote::Model], max_samples: usize) -> Vec<GroupSummary> {
    let mut grouped: BTreeMap<(String, String), Vec<&anomaly_soft_vote::Model>> = BTreeMap::new();
    for r in rows {
        grouped.entry((r.academic_year.clone(), r.entity_type.clone())).or_default().push(r);
    }

    let mut out = Vec::with_capacity(grouped.len());
    for ((academic_year, entity_type), members) in grouped {
        let mut sem_set: BTreeSet<String> = BTreeSet::new();
        let mut per_semester: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        let mut flagged: Vec<&anomaly_soft_vote::Model> = Vec::new();
        let mut high = 0usize;
        let mut medium = 0usize;
        let mut low = 0usize;
        let mut max_vote = f64::NEG_INFINITY;

        for &m in &members {
            sem_set.insert(m.semester.clone());
            let slot = per_semester.entry(m.semester.clone()).or_default();
            slot.0 += 1;
            if m.vote_score > max_vote {
                max_vote = m.vote_score;
            }
            if m.is_flagged {
                slot.1 += 1;
                flagged.push(m);
                match m.severity.as_str() {
                    "high" => high += 1,
                    "medium" => medium += 1,
                    _ => low += 1,
                }
            }
        }

        flagged.sort_by(|a, b| b.vote_score.total_cmp(&a.vote_score).then_with(|| a.entity_id.cmp(&b.entity_id)));

        let top_flagged: Vec<Value> = flagged
            .iter()
            .take(max_samples)
            .map(|r| {
                json!({
                    "entity_id": r.entity_id,
                    "semester": r.semester,
                    "vote_score": round4(r.vote_score),
                    "severity": r.severity,
                    "iforest_rank": r.iforest_rank.map(round4),
                    "lof_rank": r.lof_rank.map(round4),
                    "autoencoder_rank": r.autoencoder_rank.map(round4),
                    "features": r.features,
                })
            })
            .collect();

        out.push(GroupSummary {
            academic_year,
            entity_type,
            semesters: sem_set.into_iter().collect(),
            total_scored: members.len(),
            flagged_count: flagged.len(),
            high_severity_count: high,
            medium_severity_count: medium,
            low_severity_count: low,
            vote_score_mean: mean(members.iter().map(|r| r.vote_score)).unwrap_or(0.0),
            vote_score_max: if max_vote.is_finite() { max_vote } else { 0.0 },
            flagged_vote_score_min: flagged.iter().map(|r| r.vote_score).reduce(f64::min),
            flagged_vote_score_mean: mean(flagged.iter().map(|r| r.vote_score)),
            iforest_rank_mean_flagged: mean(flagged.iter().filter_map(|r| r.iforest_rank)),
            lof_rank_mean_flagged: mean(flagged.iter().filter_map(|r| r.lof_rank)),
            autoencoder_rank_mean_flagged: mean(flagged.iter().filter_map(|r| r.autoencoder_rank)),
            per_semester,
            feature_means_all: feature_means(&members),
            feature_means_flagged: feature_means(&flagged),
            top_flagged,
        });
    }
    out
}

fn clip(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }
    let cut: String = text.chars().take(max).collect();
    let cut = cut.rsplit_once(char::is_whitespace).map_or(cut.as_str(), |(head, _)| head);
    format!("{}...", cut.trim_end())
}

fn format_feature_map(map: &BTreeMap<String, f64>) -> String {
    if map.is_empty() {
        return "-".to_owned();
    }
    map.iter().map(|(k, v)| format!("{k}={v:.2}")).collect::<Vec<_>>().join(", ")
}

/// Renders the aggregated soft-voting statistics into a compact Indonesian text block for the LLM prompt.
pub fn format_findings(summary: &GroupSummary) -> String {
    let label = entity_label(&summary.entity_type);
    let pct = if summary.total_scored > 0 {
        summary.flagged_count as f64 * 100.0 / summary.total_scored as f64
    } else {
        0.0
    };
    let sem_breakdown = summary
        .per_semester
        .iter()
        .map(|(s, (t, f))| format!("{s}: {f}/{t} ditandai"))
        .collect::<Vec<_>>()
        .join("; ");

    let mut out = format!(
        "Tahun Akademik: {}\n\
         Entitas: {} ({})\n\
         Semester: {}\n\
         Total data dinilai: {} | Jumlah anomali ditandai (soft voting): {} ({:.2}%)\n\
         Tingkat keparahan anomali: high={}, medium={}, low={}\n\
         Skor soft voting keseluruhan: rata-rata={:.3}, maks={:.3}\n\
         Rincian per semester: {}\n",
        summary.academic_year,
        label,
        summary.entity_type,
        summary.semesters.join(", "),
        summary.total_scored,
        summary.flagged_count,
        pct,
        summary.high_severity_count,
        summary.medium_severity_count,
        summary.low_severity_count,
        summary.vote_score_mean,
        summary.vote_score_max,
        sem_breakdown,
    );

    if let (Some(fmin), Some(fmean)) = (summary.flagged_vote_score_min, summary.flagged_vote_score_mean) {
        out.push_str(&format!("Skor anomali ditandai: min={fmin:.3}, rata-rata={fmean:.3}\n"));
    }
    out.push_str(&format!(
        "Rata-rata percentile rank detektor pada anomali ditandai: iforest={}, lof={}, autoencoder={}\n",
        summary.iforest_rank_mean_flagged.map_or_else(|| "-".to_owned(), |v| format!("{v:.3}")),
        summary.lof_rank_mean_flagged.map_or_else(|| "-".to_owned(), |v| format!("{v:.3}")),
        summary.autoencoder_rank_mean_flagged.map_or_else(|| "-".to_owned(), |v| format!("{v:.3}")),
    ));
    out.push_str(&format!("Rata-rata fitur (seluruh data): {}\n", format_feature_map(&summary.feature_means_all)));
    out.push_str(&format!("Rata-rata fitur (anomali ditandai): {}\n", format_feature_map(&summary.feature_means_flagged)));

    if !summary.top_flagged.is_empty() {
        out.push_str("Contoh temuan skor tertinggi:\n");
        for (i, item) in summary.top_flagged.iter().enumerate() {
            let id = item["entity_id"].as_str().unwrap_or("-");
            let sem = item["semester"].as_str().unwrap_or("-");
            let score = item["vote_score"].as_f64().unwrap_or(0.0);
            let sev = item["severity"].as_str().unwrap_or("-");
            let feats = match &item["features"] {
                Value::Object(map) => map
                    .iter()
                    .map(|(k, v)| match v.as_f64() {
                        Some(n) => format!("{k}={n:.2}"),
                        None => format!("{k}={v}"),
                    })
                    .collect::<Vec<_>>()
                    .join(", "),
                _ => "-".to_owned(),
            };
            out.push_str(&format!("  {}. id={id}, semester={sem}, skor={score:.3} ({sev}), fitur: {feats}\n", i + 1));
        }
    }
    out
}

const ANALYSIS_SYSTEM: &str = "Kamu adalah analis kepatuhan akademik perguruan tinggi Indonesia. \
Susun penjelasan deskriptif yang jelas, objektif, dan terstruktur dalam Bahasa Indonesia mengenai \
hasil deteksi anomali soft voting (gabungan Isolation Forest, LOF, dan Dense Autoencoder) berdasarkan \
TEMUAN DATA dan REFERENSI REGULASI yang diberikan. \
Bahas: (1) ringkasan jumlah dan sebaran anomali per semester serta tingkat keparahannya, \
(2) perbandingan rata-rata fitur data anomali terhadap keseluruhan data serta kontribusi ketiga detektor, \
(3) kaitkan temuan dengan regulasi yang relevan dengan mencantumkan nomor sumbernya seperti [1] \
(jika tidak ada regulasi yang cocok, nyatakan dengan jujur), dan \
(4) rekomendasi tindak lanjut verifikasi data yang konkret dan singkat. \
Gunakan HANYA angka dan fakta dari TEMUAN DATA serta aturan dari REFERENSI REGULASI; jangan mengarang fakta.";

const REVOKED_RULE: &str =
    " Sumber regulasi berstatus DICABUT sudah tidak berlaku; sebutkan hal itu jika merujuknya.";

/// Builds a descriptive-analysis prompt formatted for `kind`.
pub fn build_analysis_prompt(kind: LlmKind, summary: &GroupSummary, hits: &[Hit], max_body_chars: usize) -> String {
    let mut regs = String::new();
    for (i, hit) in hits.iter().enumerate() {
        let status = if hit.status == "active" { "berlaku" } else { "DICABUT" };
        regs.push_str(&format!("[{}] {} (status: {status})\n{}\n\n", i + 1, hit.citation(), clip(hit.body(), max_body_chars)));
    }
    if regs.is_empty() {
        regs.push_str("(tidak ada referensi regulasi yang ditemukan)\n\n");
    }

    let mut system = ANALYSIS_SYSTEM.to_owned();
    if hits.iter().any(|h| h.status != "active") {
        system.push_str(REVOKED_RULE);
    }

    let findings = format_findings(summary);
    let user_msg = format!(
        "TEMUAN DATA:\n{findings}\nREFERENSI REGULASI:\n{regs}\
         TUGAS: Berikan analisis deskriptif lengkap dalam Bahasa Indonesia untuk tahun akademik {} kategori {}.",
        summary.academic_year,
        entity_label(&summary.entity_type),
    );

    match kind {
        LlmKind::Qwen => format!("<|im_start|>system\n{system}<|im_end|>\n<|im_start|>user\n{user_msg}<|im_end|>\n<|im_start|>assistant\n"),
        LlmKind::Qwen3 => format!("<|im_start|>system\n{system}<|im_end|>\n<|im_start|>user\n{user_msg}<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n\n"),
        LlmKind::Gemma | LlmKind::Gemma1b => format!("<bos><start_of_turn>user\n{system}\n\n{user_msg}<end_of_turn>\n<start_of_turn>model\n"),
    }
}

fn fit_analysis_prompt(kind: LlmKind, summary: &GroupSummary, mut hits: Vec<Hit>) -> Result<(String, Vec<Hit>)> {
    let llm = LlmService::global(kind)?;
    let budget = kind.max_prompt_tokens();
    loop {
        let prompt = build_analysis_prompt(kind, summary, &hits, DEFAULT_BODY_CHARS);
        if hits.len() <= 1 || llm.count_tokens(&prompt)? <= budget {
            return Ok((prompt, hits));
        }
        hits.pop();
    }
}

fn citations_json(hits: &[Hit]) -> Value {
    let items: Vec<Value> = hits
        .iter()
        .map(|h| {
            json!({
                "chunk_id": h.chunk_id,
                "regulation_id": h.regulation_id,
                "regulation": h.regulation,
                "heading": h.heading,
                "citation": h.citation(),
                "status": h.status,
                "score": round4(h.score),
            })
        })
        .collect();
    Value::Array(items)
}

async fn resolve_soft_vote_run(db: &DatabaseConnection, explicit: Option<Uuid>) -> Result<Uuid> {
    if let Some(id) = explicit {
        return Ok(id);
    }
    let row = experiment_run::Entity::find()
        .filter(experiment_run::Column::Kind.eq("anomaly_soft_voting"))
        .filter(experiment_run::Column::Status.eq("done"))
        .filter(experiment_run::Column::DeletedAt.is_null())
        .order_by_desc(experiment_run::Column::CreatedAt)
        .order_by_desc(experiment_run::Column::Id)
        .one(db)
        .await?;
    match row {
        Some(r) => Ok(r.id),
        None => bail!(
            "No completed soft-voting run found in compliance.experiment_runs (run `compliance:analyze-soft-voting` or `compliance:analyze-pipeline` first)"
        ),
    }
}

/// Loads saved soft-voting results, retrieves governing regulations via hybrid RAG, generates a
/// descriptive explanation per `(academic_year, entity_type)` using the local LLM, and persists the
/// analyses into `compliance.anomaly_rag_analyses`.
pub async fn run_and_save_rag_analysis(db: &DatabaseConnection, cfg: &RagAnalysisConfig) -> Result<RagAnalysisRunSummary> {
    run_and_save_rag_analysis_with_progress(db, cfg, |_, _, _| {}).await
}

/// Same as [`run_and_save_rag_analysis`], invoking `on_progress(current, total, message)` as each
/// `(academic_year, entity_type)` group finishes.
pub async fn run_and_save_rag_analysis_with_progress(
    db: &DatabaseConnection,
    cfg: &RagAnalysisConfig,
    mut on_progress: impl FnMut(usize, usize, &str) + Send,
) -> Result<RagAnalysisRunSummary> {
    let started = Utc::now().naive_utc();
    let soft_vote_run_id = resolve_soft_vote_run(db, cfg.soft_vote_run_id).await?;

    let mut query = anomaly_soft_vote::Entity::find()
        .filter(anomaly_soft_vote::Column::RunId.eq(soft_vote_run_id))
        .filter(anomaly_soft_vote::Column::DeletedAt.is_null());
    if let Some(ay) = &cfg.academic_year {
        query = query.filter(anomaly_soft_vote::Column::AcademicYear.eq(ay.clone()));
    }
    let vote_rows = query.all(db).await?;
    if vote_rows.is_empty() {
        bail!("No rows found in compliance.anomaly_soft_votes for run {soft_vote_run_id}");
    }

    let groups = summarize_groups(&vote_rows, cfg.max_samples);
    apply_backend_preference(db).await;

    let retrieval_opts = RetrievalOptions {
        mode: SearchMode::Hybrid,
        top_k: cfg.top_k.clamp(1, 10),
        include_revoked: cfg.include_revoked,
        rerank: true,
    };

    // Retrieve regulations once per distinct entity_type to avoid redundant searches/embeddings.
    let mut reg_cache: BTreeMap<String, Vec<Hit>> = BTreeMap::new();
    for g in &groups {
        if !reg_cache.contains_key(&g.entity_type) {
            let q = retrieval_query_for(&g.entity_type);
            let hits = retrieve::search(db, q, retrieval_opts).await?;
            reg_cache.insert(g.entity_type.clone(), hits);
        }
    }

    let run_id = Uuid::now_v7();
    let mut models_to_insert = Vec::with_capacity(groups.len());
    let mut item_summaries = Vec::with_capacity(groups.len());

    let total_groups = groups.len();
    on_progress(0, total_groups, &format!("Starting RAG analysis for {total_groups} group(s)"));

    for (idx, g) in groups.iter().enumerate() {
        let label = format!("Analyzing academic_year={} entity={} ({}/{})", g.academic_year, g.entity_type, idx + 1, total_groups);
        on_progress(idx, total_groups, &label);

        let retrieval_query = retrieval_query_for(&g.entity_type).to_owned();
        let raw_hits = reg_cache.get(&g.entity_type).cloned().unwrap_or_default();
        let kind = cfg.model;
        let gen_params = cfg.gen_params.clone();
        let group_clone = g.clone();

        let (used_hits, stats) = tokio::task::spawn_blocking(move || -> Result<(Vec<Hit>, crate::services::ai::generation::GenStats)> {
            let (prompt, used_hits) = fit_analysis_prompt(kind, &group_clone, raw_hits)?;
            let stats = LlmService::global(kind)?.generate(&prompt, &gen_params, |_| true)?;
            Ok((used_hits, stats))
        })
        .await??;

        let now = Utc::now().naive_utc();
        models_to_insert.push(anomaly_rag_analysis::ActiveModel {
            id: Set(Uuid::now_v7()),
            run_id: Set(run_id),
            soft_vote_run_id: Set(soft_vote_run_id),
            academic_year: Set(g.academic_year.clone()),
            entity_type: Set(g.entity_type.clone()),
            semesters: Set(json!(g.semesters)),
            total_scored: Set(i32::try_from(g.total_scored).unwrap_or(i32::MAX)),
            flagged_count: Set(i32::try_from(g.flagged_count).unwrap_or(i32::MAX)),
            high_severity_count: Set(i32::try_from(g.high_severity_count).unwrap_or(i32::MAX)),
            medium_severity_count: Set(i32::try_from(g.medium_severity_count).unwrap_or(i32::MAX)),
            low_severity_count: Set(i32::try_from(g.low_severity_count).unwrap_or(i32::MAX)),
            summary_stats: Set(g.to_json()),
            retrieval_query: Set(retrieval_query),
            citations: Set(citations_json(&used_hits)),
            explanation: Set(stats.text.trim().to_owned()),
            llm_model: Set(kind.label().to_owned()),
            prompt_tokens: Set(i32::try_from(stats.prompt_tokens).ok()),
            new_tokens: Set(i32::try_from(stats.new_tokens).ok()),
            generation_ms: Set(i64::try_from(stats.generation_ms).ok()),
            created_at: Set(Some(now)),
            updated_at: Set(Some(now)),
            deleted_at: Set(None),
            sync_at: Set(None),
            created_by: Set(None),
            updated_by: Set(None),
        });

        item_summaries.push(RagAnalysisItemSummary {
            academic_year: g.academic_year.clone(),
            entity_type: g.entity_type.clone(),
            total_scored: g.total_scored,
            flagged_count: g.flagged_count,
            citation_count: used_hits.len(),
            new_tokens: stats.new_tokens,
            generation_ms: stats.generation_ms,
        });
        let done_label = format!("Completed academic_year={} entity={} ({}/{})", g.academic_year, g.entity_type, idx + 1, total_groups);
        on_progress(idx + 1, total_groups, &done_label);
    }

    let finished = Utc::now().naive_utc();
    let txn = db.begin().await?;
    experiment_run::Entity::insert(experiment_run::ActiveModel {
        id: Set(run_id),
        name: Set(format!("anomaly_rag {}", started.format("%Y-%m-%d %H:%M"))),
        kind: Set("anomaly_rag".to_owned()),
        model_version: Set(Some(cfg.model.label().to_owned())),
        seed: Set(None),
        config: Set(json!({
            "soft_vote_run_id": soft_vote_run_id,
            "academic_year": cfg.academic_year,
            "model": cfg.model.id(),
            "top_k": retrieval_opts.top_k,
            "include_revoked": cfg.include_revoked,
            "max_samples": cfg.max_samples,
            "temperature": cfg.gen_params.temperature,
            "max_new_tokens": cfg.gen_params.max_new_tokens,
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

    anomaly_rag_analysis::Entity::insert_many(models_to_insert).exec(&txn).await?;
    txn.commit().await?;

    Ok(RagAnalysisRunSummary { run_id, soft_vote_run_id, model: cfg.model, items: item_summaries })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vote(ay: &str, sem: &str, entity_type: &str, id: u128, score: f64, severity: &str, flagged: bool, credits: f64) -> anomaly_soft_vote::Model {
        anomaly_soft_vote::Model {
            id: Uuid::new_v4(),
            run_id: Uuid::from_u128(10),
            iforest_run_id: None,
            lof_run_id: None,
            autoencoder_run_id: None,
            academic_year_id: None,
            academic_year: ay.into(),
            semester: sem.into(),
            entity_type: entity_type.into(),
            entity_id: Uuid::from_u128(id),
            iforest_rank: Some(score),
            lof_rank: Some(score),
            autoencoder_rank: Some(score),
            vote_score: score,
            severity: severity.into(),
            is_flagged: flagged,
            features: Some(json!({ "credits": credits, "classes": 4.0 })),
            weights: json!({ "iforest": 1.0, "lof": 1.0, "autoencoder": 1.0 }),
            created_at: None,
            updated_at: None,
            deleted_at: None,
            sync_at: None,
            created_by: None,
            updated_by: None,
        }
    }

    #[test]
    fn summarizes_soft_votes_grouped_by_academic_year_and_entity_type() {
        let rows = vec![
            vote("2023", "20231", "lecturer", 1, 0.99, "high", true, 24.0),
            vote("2023", "20232", "lecturer", 2, 0.96, "medium", true, 18.0),
            vote("2023", "20231", "lecturer", 3, 0.25, "low", false, 10.0),
            vote("2024", "20241", "class", 4, 0.91, "low", true, 3.0),
        ];

        let groups = summarize_groups(&rows, 5);
        assert_eq!(groups.len(), 2);

        let g23 = groups.iter().find(|g| g.academic_year == "2023" && g.entity_type == "lecturer").unwrap();
        assert_eq!(g23.semesters, vec!["20231", "20232"]);
        assert_eq!(g23.total_scored, 3);
        assert_eq!(g23.flagged_count, 2);
        assert_eq!((g23.high_severity_count, g23.medium_severity_count, g23.low_severity_count), (1, 1, 0));
        assert_eq!(g23.per_semester.get("20231"), Some(&(2, 1)));
        assert_eq!(g23.per_semester.get("20232"), Some(&(1, 1)));
        assert_eq!(g23.top_flagged.len(), 2);
        assert_eq!(g23.feature_means_flagged.get("credits").copied(), Some(21.0));
    }

    #[test]
    fn prompt_includes_stats_and_regulation_status() {
        let rows = vec![vote("2023", "20231", "lecturer", 1, 0.99, "high", true, 24.0)];
        let summary = summarize_groups(&rows, 5).into_iter().next().unwrap();
        let hit = Hit {
            chunk_id: Uuid::nil(),
            regulation_id: Uuid::nil(),
            regulation: "PP No 37 2009".into(),
            number: Some("37".into()),
            year: Some(2009),
            status: "active".into(),
            heading: Some("Pasal 10".into()),
            content: "Pasal 10\n\nBeban kerja dosen paling banyak 16 SKS.".into(),
            score: 0.9,
        };
        let prompt = build_analysis_prompt(LlmKind::Qwen, &summary, &[hit], DEFAULT_BODY_CHARS);
        assert!(prompt.contains("Tahun Akademik: 2023"));
        assert!(prompt.contains("high=1"));
        assert!(prompt.contains("[1] PP No 37 2009, Pasal 10 (status: berlaku)"));
        assert!(prompt.ends_with("<|im_start|>assistant\n"));
    }

    #[test]
    fn qwen3_and_gemma_prompts_use_expected_chat_formats() {
        let rows = vec![vote("2024", "20241", "student", 2, 0.95, "medium", true, 20.0)];
        let summary = summarize_groups(&rows, 5).into_iter().next().unwrap();
        assert!(build_analysis_prompt(LlmKind::Qwen3, &summary, &[], DEFAULT_BODY_CHARS).ends_with("<think>\n\n</think>\n\n"));
        assert!(build_analysis_prompt(LlmKind::Gemma, &summary, &[], DEFAULT_BODY_CHARS).ends_with("<start_of_turn>model\n"));
    }
}
