use std::collections::HashSet;

use chrono::Utc;
use salvo::async_trait;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, IntoActiveModel, QueryFilter,
    Set, TransactionTrait,
};
use uuid::Uuid;

use crate::models::location::provinces;
use crate::tasks::location::{
    ProvinceIndex, SyncOptions, SyncStats, canonical_province_alias, fetch_provinces,
    filter_provinces, make_client, progress_bar, resolve_indonesia_country_id, slugify_snake,
    spinner,
};
use crate::tasks::progress::TaskProgress;
use crate::tasks::Task;

pub struct SyncProvincesTask;

async fn execute(
    db: &DatabaseConnection,
    args: &[String],
    reporter: &TaskProgress,
) -> Result<(), Box<dyn std::error::Error>> {
    let opts = SyncOptions::parse(args);
    reporter.info(
        Some("fetch"),
        Some(5),
        "Fetching provinces from nomor.net...",
    );

    let sp = spinner("Fetching provinces from nomor.net...");
    let client = make_client()?;
    let remote = filter_provinces(fetch_provinces(&client).await?, opts.province.as_deref());
    sp.finish_with_message(format!("Fetched {} provinces", remote.len()));

    let country_id = resolve_indonesia_country_id(db).await?;
    let existing = provinces::Entity::find()
        .filter(provinces::Column::DeletedAt.is_null())
        .all(db)
        .await?;

    let mut next_code = existing
        .iter()
        .filter_map(|p| p.code.as_deref()?.trim().parse::<u32>().ok())
        .max()
        .unwrap_or(0)
        + 1;

    let index = ProvinceIndex::build(existing);
    let pb = progress_bar(remote.len() as u64, "Syncing provinces...");
    let txn = db.begin().await?;
    let now = Utc::now().naive_utc();
    let mut stats = SyncStats {
        fetched: remote.len(),
        ..Default::default()
    };
    let mut seen_aliases = HashSet::new();

    for (i, row) in remote.iter().enumerate() {
        pb.set_message(format!("{} ({})", row.name, row.state_ministry_full_code));
        let alias = canonical_province_alias(&row.name);
        if !seen_aliases.insert(alias) {
            stats.duplicates_prevented += 1;
            pb.inc(1);
            continue;
        }

        if let Some(found) = index.resolve(&row.name, Some(&row.state_ministry_full_code)) {
            let mut changed = false;
            let mut active = found.clone().into_active_model();

            if found
                .state_ministry_full_code
                .as_deref()
                .map(str::trim)
                .unwrap_or("")
                != row.state_ministry_full_code
            {
                active.state_ministry_full_code = Set(Some(row.state_ministry_full_code.clone()));
                changed = true;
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
            if found.country_id.is_none() && country_id.is_some() {
                active.country_id = Set(country_id);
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
            let code = format!("{:02}", next_code);
            next_code += 1;
            provinces::ActiveModel {
                id: Set(Uuid::now_v7()),
                code: Set(Some(code)),
                name: Set(Some(row.name.clone())),
                dikti_code: Set(None),
                epsbed_code: Set(None),
                slug: Set(Some(slugify_snake(&row.name))),
                description: Set(None),
                alt_slug: Set(None),
                state_ministry_code: Set(None),
                state_ministry_full_code: Set(Some(row.state_ministry_full_code.clone())),
                state_post_department_code: Set(None),
                state_ministry_name: Set(Some(row.name.to_uppercase())),
                dikti_name: Set(None),
                validation_code: Set(None),
                latitude: Set(Some(0.0)),
                longitude: Set(Some(0.0)),
                zoom: Set(Some(0)),
                country_id: Set(country_id),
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
                "  [INSERTED] {} ({})",
                row.name, row.state_ministry_full_code
            ));
            stats.inserted += 1;
        }

        pb.inc(1);
        let pct = 10 + (((i + 1) * 85) / remote.len().max(1)) as u8;
        reporter.info(Some("sync"), Some(pct), format!("Processed {}", row.name));
    }

    if opts.dry_run {
        txn.rollback().await?;
    } else {
        txn.commit().await?;
    }
    pb.finish_with_message("done");
    stats.print_summary("Provinces", opts.dry_run);
    reporter.complete("Province sync finished", Some(stats.to_json(opts.dry_run)));
    Ok(())
}

#[async_trait]
impl Task for SyncProvincesTask {
    fn name(&self) -> &str {
        "location:sync-provinces"
    }

    fn description(&self) -> &str {
        "Sync location.provinces from nomor.net (--dry-run, --province=<name>)"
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
