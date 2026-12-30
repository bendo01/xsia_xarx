use std::collections::HashSet;

use chrono::Utc;
use salvo::async_trait;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, IntoActiveModel, QueryFilter,
    Set, TransactionTrait,
};
use uuid::Uuid;

use crate::models::location::{provinces, regencies};
use crate::tasks::location::{
    ProvinceIndex, RegencyIndex, SyncOptions, SyncStats, fetch_regencies, make_client,
    normalize_key, progress_bar, resolve_regency_type_ids, slugify_snake, spinner, strip_dots,
};
use crate::tasks::progress::TaskProgress;
use crate::tasks::Task;

pub struct SyncRegenciesTask;

async fn execute(
    db: &DatabaseConnection,
    args: &[String],
    reporter: &TaskProgress,
) -> Result<(), Box<dyn std::error::Error>> {
    let opts = SyncOptions::parse(args);
    reporter.info(Some("fetch"), Some(5), "Fetching regencies from nomor.net...");

    let sp = spinner("Fetching regencies from nomor.net...");
    let client = make_client()?;
    let remote = fetch_regencies(&client, opts.province.as_deref()).await?;
    sp.finish_with_message(format!("Fetched {} regencies", remote.len()));

    let regency_types = resolve_regency_type_ids(db).await?;
    let province_rows = provinces::Entity::find()
        .filter(provinces::Column::DeletedAt.is_null())
        .all(db)
        .await?;
    let province_index = ProvinceIndex::build(province_rows);

    let existing_rows = regencies::Entity::find()
        .filter(regencies::Column::DeletedAt.is_null())
        .all(db)
        .await?;
    let regency_index = RegencyIndex::build(existing_rows);

    let pb = progress_bar(remote.len() as u64, "Syncing regencies...");
    let txn = db.begin().await?;
    let now = Utc::now().naive_utc();
    let mut stats = SyncStats {
        fetched: remote.len(),
        ..Default::default()
    };
    let mut seen_keys: HashSet<(Uuid, Uuid, String)> = HashSet::new();
    let mut seen_codes: HashSet<String> = HashSet::new();

    for (i, row) in remote.iter().enumerate() {
        pb.set_message(format!("{} {} ({})", row.type_label, row.name, row.province_name));

        let prov_code_prefix = row
            .state_ministry_full_code
            .as_deref()
            .and_then(|c| c.split('.').next());
        let Some(province) = province_index.resolve(&row.province_name, prov_code_prefix) else {
            pb.println(format!(
                "  [SKIP] Province not found for {} {}: '{}' (run location:sync-provinces first)",
                row.type_label, row.name, row.province_name
            ));
            stats.skipped += 1;
            pb.inc(1);
            continue;
        };

        let regency_type_id = regency_types.for_label(&row.type_label);
        let name_key = normalize_key(&row.name);
        if !seen_keys.insert((province.id, regency_type_id, name_key)) {
            stats.duplicates_prevented += 1;
            pb.inc(1);
            continue;
        }
        if let Some(mc) = row.state_ministry_full_code.as_deref() {
            if !seen_codes.insert(mc.to_string()) {
                stats.duplicates_prevented += 1;
                pb.inc(1);
                continue;
            }
        }

        let stripped_code = row.state_ministry_full_code.as_deref().map(strip_dots);

        if let Some(found) = regency_index.resolve(
            province.id,
            regency_type_id,
            &row.name,
            row.state_ministry_full_code.as_deref(),
        ) {
            let mut changed = false;
            let mut active = found.clone().into_active_model();

            if found.province_id != province.id {
                active.province_id = Set(province.id);
                changed = true;
            }
            if found.regency_type_id != regency_type_id {
                active.regency_type_id = Set(regency_type_id);
                changed = true;
            }
            if let Some(ref mc) = row.state_ministry_full_code {
                if found.state_ministry_full_code.as_deref().map(str::trim).unwrap_or("") != mc {
                    active.state_ministry_full_code = Set(Some(mc.clone()));
                    changed = true;
                }
            }
            if let Some(ref code) = stripped_code {
                if found.code.as_deref().map(str::trim).unwrap_or("").is_empty() {
                    active.code = Set(Some(code.clone()));
                    changed = true;
                }
            }
            if let Some(ref postal) = row.postal_range {
                let current = found
                    .state_post_department_code
                    .as_deref()
                    .map(|s| s.replace('\u{00a0}', " ").split_whitespace().collect::<Vec<_>>().join(" "))
                    .unwrap_or_default();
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
                active.update(&txn).await?;
                stats.updated += 1;
            } else {
                stats.unchanged += 1;
            }
        } else {
            let slug = slugify_snake(&format!("{} {}", row.province_name, row.name));
            regencies::ActiveModel {
                id: Set(Uuid::now_v7()),
                code: Set(stripped_code),
                name: Set(Some(row.name.clone())),
                dikti_code: Set(None),
                epsbed_code: Set(None),
                province_id: Set(province.id),
                regency_type_id: Set(regency_type_id),
                slug: Set(Some(slug)),
                description: Set(None),
                alt_slug: Set(None),
                state_ministry_code: Set(None),
                state_ministry_full_code: Set(row.state_ministry_full_code.clone()),
                state_post_department_code: Set(row.postal_range.clone()),
                state_ministry_name: Set(Some(row.name.to_uppercase())),
                dikti_name: Set(None),
                validation_code: Set(None),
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
            pb.println(format!(
                "  [INSERTED] {} {} ({})",
                row.type_label, row.name, row.province_name
            ));
            stats.inserted += 1;
        }

        pb.inc(1);
        if i % 25 == 0 || i + 1 == remote.len() {
            let pct = 10 + (((i + 1) * 85) / remote.len().max(1)) as u8;
            reporter.info(
                Some("sync"),
                Some(pct),
                format!("Processed {}/{} regencies", i + 1, remote.len()),
            );
        }
    }

    if opts.dry_run {
        txn.rollback().await?;
    } else {
        txn.commit().await?;
    }
    pb.finish_with_message("done");
    stats.print_summary("Regencies", opts.dry_run);
    reporter.complete("Regency sync finished", Some(stats.to_json(opts.dry_run)));
    Ok(())
}

#[async_trait]
impl Task for SyncRegenciesTask {
    fn name(&self) -> &str {
        "location:sync-regencies"
    }

    fn description(&self) -> &str {
        "Sync location.regencies from nomor.net (--dry-run, --province=<name>)"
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
