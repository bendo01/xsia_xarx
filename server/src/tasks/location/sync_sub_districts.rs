use std::collections::{HashMap, HashSet};

use chrono::Utc;
use salvo::async_trait;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, IntoActiveModel, QueryFilter,
    Set, TransactionTrait,
};
use uuid::Uuid;

use crate::models::location::{provinces, regencies, sub_districts};
use crate::tasks::location::{
    ProvinceIndex, RegencyIndex, SyncOptions, SyncStats, fetch_provinces,
    fetch_sub_districts_for_province, filter_provinces, make_client, ministry_parent_code,
    normalize_key, progress_bar, resolve_regency_type_ids, slugify_snake, spinner, strip_dots,
    strip_parenthetical,
};
use crate::tasks::progress::TaskProgress;
use crate::tasks::Task;

pub struct SyncSubDistrictsTask;

async fn execute(
    db: &DatabaseConnection,
    args: &[String],
    reporter: &TaskProgress,
) -> Result<(), Box<dyn std::error::Error>> {
    let opts = SyncOptions::parse(args);
    let sp = spinner("Fetching province list from nomor.net...");
    let client = make_client()?;
    let remote_provinces =
        filter_provinces(fetch_provinces(&client).await?, opts.province.as_deref());
    sp.finish_with_message(format!("Found {} provinces to sync", remote_provinces.len()));

    let regency_types = resolve_regency_type_ids(db).await?;
    let province_index = ProvinceIndex::build(
        provinces::Entity::find()
            .filter(provinces::Column::DeletedAt.is_null())
            .all(db)
            .await?,
    );
    let regency_index = RegencyIndex::build(
        regencies::Entity::find()
            .filter(regencies::Column::DeletedAt.is_null())
            .all(db)
            .await?,
    );

    // Index existing sub-districts scoped by regency_id to prevent duplicates within the same regency.
    let existing = sub_districts::Entity::find()
        .filter(sub_districts::Column::DeletedAt.is_null())
        .all(db)
        .await?;
    let mut by_regency_and_name: HashMap<(Uuid, String), sub_districts::Model> = HashMap::new();
    let mut by_regency_and_code: HashMap<(Uuid, String), sub_districts::Model> = HashMap::new();
    let mut seen_regency_and_name: HashSet<(Uuid, String)> = HashSet::new();
    let mut seen_regency_and_code: HashSet<(Uuid, String)> = HashSet::new();

    for row in existing {
        let name_key = normalize_key(&row.name);
        let stripped = strip_parenthetical(&row.name);
        seen_regency_and_name.insert((row.regency_id, name_key.clone()));
        by_regency_and_name
            .entry((row.regency_id, name_key.clone()))
            .or_insert_with(|| row.clone());
        if !stripped.is_empty() && stripped != name_key {
            by_regency_and_name
                .entry((row.regency_id, stripped))
                .or_insert_with(|| row.clone());
        }
        if let Some(mc) = row.state_ministry_full_code.as_deref() {
            let c = mc.trim();
            if !c.is_empty() {
                seen_regency_and_code.insert((row.regency_id, c.to_string()));
                by_regency_and_code
                    .entry((row.regency_id, c.to_string()))
                    .or_insert_with(|| row.clone());
            }
        }
    }

    let pb = progress_bar(remote_provinces.len() as u64, "Syncing sub-districts...");
    let mut total = SyncStats::default();
    let now = Utc::now().naive_utc();

    for (p_idx, rp) in remote_provinces.iter().enumerate() {
        pb.set_message(format!("Fetching {}", rp.name));
        let Some(province) = province_index.resolve(&rp.name, Some(&rp.state_ministry_full_code))
        else {
            pb.println(format!(
                "  [SKIP] Province '{}' not found in DB (run location:sync-provinces first)",
                rp.name
            ));
            total.skipped += 1;
            pb.inc(1);
            continue;
        };

        let remote_rows = fetch_sub_districts_for_province(&client, &rp.name).await?;
        let mut p_stats = SyncStats {
            fetched: remote_rows.len(),
            ..Default::default()
        };
        let txn = db.begin().await?;

        for row in remote_rows {
            let regency_type_id = regency_types.for_label(&row.regency_type_label);
            let regency_code = row
                .state_ministry_full_code
                .as_deref()
                .and_then(ministry_parent_code);
            let Some(regency) = regency_index.resolve(
                province.id,
                regency_type_id,
                &row.regency_name,
                regency_code.as_deref(),
            ) else {
                p_stats.skipped += 1;
                continue;
            };

            let name_key = normalize_key(&row.name);
            let stripped_name = strip_parenthetical(&row.name);
            let min_code = row.state_ministry_full_code.as_deref().map(str::trim);

            // Prevent duplicate within the same regency by matching ministry code first, then name.
            let existing_match = min_code
                .and_then(|c| by_regency_and_code.get(&(regency.id, c.to_string())))
                .or_else(|| by_regency_and_name.get(&(regency.id, name_key.clone())))
                .or_else(|| {
                    if !stripped_name.is_empty() && stripped_name != name_key {
                        by_regency_and_name.get(&(regency.id, stripped_name.clone()))
                    } else {
                        None
                    }
                })
                .cloned();

            if let Some(found) = existing_match {
                let mut changed = false;
                let mut active = found.clone().into_active_model();

                if let Some(mc) = min_code {
                    let current = found
                        .state_ministry_full_code
                        .as_deref()
                        .map(str::trim)
                        .unwrap_or("");
                    if current != mc {
                        active.state_ministry_full_code = Set(Some(mc.to_string()));
                        changed = true;
                    }
                    let stripped = strip_dots(mc);
                    if (found.code.trim().is_empty()
                        || found.code.eq_ignore_ascii_case("Not Found Code"))
                        && !stripped.is_empty()
                    {
                        active.code = Set(stripped);
                        changed = true;
                    }
                }
                if let Some(ref postal) = row.postal_code {
                    let current = found
                        .state_post_department_code
                        .as_deref()
                        .map(str::trim)
                        .unwrap_or("");
                    if current.is_empty() {
                        active.state_post_department_code = Set(Some(postal.clone()));
                        changed = true;
                    }
                }
                if found
                    .state_ministry_name
                    .as_deref()
                    .map(str::trim)
                    .unwrap_or("")
                    .is_empty()
                {
                    active.state_ministry_name = Set(Some(row.name.to_uppercase()));
                    changed = true;
                }

                if changed {
                    active.sync_at = Set(Some(now));
                    active.updated_at = Set(Some(now));
                    let updated = active.update(&txn).await?;
                    by_regency_and_name.insert((regency.id, name_key), updated.clone());
                    if let Some(mc) = min_code {
                        by_regency_and_code.insert((regency.id, mc.to_string()), updated);
                    }
                    p_stats.updated += 1;
                } else {
                    p_stats.unchanged += 1;
                }
                continue;
            }

            // Guard against duplicates inside the same regency during this sync run.
            if seen_regency_and_name.contains(&(regency.id, name_key.clone()))
                || min_code
                    .map(|c| seen_regency_and_code.contains(&(regency.id, c.to_string())))
                    .unwrap_or(false)
            {
                p_stats.duplicates_prevented += 1;
                continue;
            }

            let code = min_code
                .map(strip_dots)
                .filter(|s| !s.is_empty())
                .or_else(|| row.postal_code.clone())
                .unwrap_or_default();
            let slug = slugify_snake(&format!(
                "{} {} {}",
                rp.name, row.regency_name, row.name
            ));
            let inserted = sub_districts::ActiveModel {
                id: Set(Uuid::now_v7()),
                code: Set(code),
                name: Set(row.name.clone()),
                dikti_code: Set(None),
                regency_id: Set(regency.id),
                slug: Set(Some(slug)),
                alt_slug: Set(None),
                state_ministry_code: Set(None),
                state_ministry_full_code: Set(row.state_ministry_full_code.clone()),
                state_post_department_code: Set(row.postal_code.clone()),
                state_ministry_name: Set(Some(row.name.to_uppercase())),
                dikti_name: Set(None),
                validation_code: Set(None),
                agriculture_department_name: Set(None),
                latitude: Set(Some(0.0)),
                longitude: Set(Some(0.0)),
                zoom: Set(Some(0)),
                created_at: Set(Some(now)),
                updated_at: Set(Some(now)),
                sync_at: Set(Some(now)),
                deleted_at: Set(None),
                created_by: Set(None),
                updated_by: Set(None),
            }
            .insert(&txn)
            .await?;

            seen_regency_and_name.insert((regency.id, name_key.clone()));
            by_regency_and_name.insert((regency.id, name_key), inserted.clone());
            if let Some(mc) = min_code {
                seen_regency_and_code.insert((regency.id, mc.to_string()));
                by_regency_and_code.insert((regency.id, mc.to_string()), inserted);
            }
            p_stats.inserted += 1;
        }

        if opts.dry_run {
            txn.rollback().await?;
        } else {
            txn.commit().await?;
        }
        total.add(&p_stats);
        pb.inc(1);
        pb.set_message(format!(
            "{}: +{} ~{} ={} dup:{}",
            rp.name, p_stats.inserted, p_stats.updated, p_stats.unchanged, p_stats.duplicates_prevented
        ));
        let pct = (((p_idx + 1) * 100) / remote_provinces.len().max(1)) as u8;
        reporter.info(
            Some("sync"),
            Some(pct),
            format!(
                "{} (+{} inserted, ~{} updated, {} dup prevented)",
                rp.name, p_stats.inserted, p_stats.updated, p_stats.duplicates_prevented
            ),
        );
    }

    pb.finish_with_message("done");
    total.print_summary("Sub-districts", opts.dry_run);
    reporter.complete(
        "Sub-district sync finished",
        Some(total.to_json(opts.dry_run)),
    );
    Ok(())
}

#[async_trait]
impl Task for SyncSubDistrictsTask {
    fn name(&self) -> &str {
        "location:sync-sub-districts"
    }

    fn description(&self) -> &str {
        "Sync location.sub_districts from nomor.net, preventing duplicates within the same regency (--dry-run, --province=<name>)"
    }

    async fn run(
        &self,
        db: &DatabaseConnection,
        args: &[String],
    ) -> Result<(), Box<dyn std::error::Error>> {
        let reporter = TaskProgress::noop(self.name());
        execute(db, args, &reporter).await
    }

    async fn run_with_progress(
        &self,
        db: &DatabaseConnection,
        args: &[String],
        reporter: &TaskProgress,
    ) -> Result<(), Box<dyn std::error::Error>> {
        execute(db, args, reporter).await
    }
}
