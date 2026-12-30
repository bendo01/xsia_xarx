use std::collections::{HashMap, HashSet};

use chrono::Utc;
use salvo::async_trait;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, IntoActiveModel, QueryFilter,
    Set, TransactionTrait,
};
use uuid::Uuid;

use crate::models::location::{provinces, regencies, sub_districts, villages};
use crate::tasks::location::{
    ProvinceIndex, RegencyIndex, SyncOptions, SyncStats, fetch_provinces,
    fetch_villages_for_province, filter_provinces, make_client, ministry_parent_code,
    normalize_key, progress_bar, resolve_regency_type_ids, slugify_kebab, spinner,
    strip_parenthetical,
};
use crate::tasks::progress::TaskProgress;
use crate::tasks::Task;

pub struct SyncVillagesTask;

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
    let regency_rows = regencies::Entity::find()
        .filter(regencies::Column::DeletedAt.is_null())
        .all(db)
        .await?;
    let regency_index = RegencyIndex::build(regency_rows);

    let sub_rows = sub_districts::Entity::find()
        .filter(sub_districts::Column::DeletedAt.is_null())
        .all(db)
        .await?;
    let mut sub_by_ministry_code: HashMap<String, Uuid> = HashMap::new();
    let mut sub_by_regency_and_name: HashMap<(Uuid, String), Uuid> = HashMap::new();
    for sd in sub_rows {
        if let Some(mc) = sd.state_ministry_full_code.as_deref() {
            let c = mc.trim();
            if !c.is_empty() {
                sub_by_ministry_code.entry(c.to_string()).or_insert(sd.id);
            }
        }
        let key = normalize_key(&sd.name);
        let stripped = strip_parenthetical(&sd.name);
        sub_by_regency_and_name
            .entry((sd.regency_id, key.clone()))
            .or_insert(sd.id);
        if !stripped.is_empty() && stripped != key {
            sub_by_regency_and_name
                .entry((sd.regency_id, stripped))
                .or_insert(sd.id);
        }
    }

    let pb = progress_bar(remote_provinces.len() as u64, "Syncing villages...");
    let mut total = SyncStats::default();
    let now = Utc::now().naive_utc();

    for (p_idx, rp) in remote_provinces.iter().enumerate() {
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

        let pb_fetch = pb.clone();
        let prov_name = rp.name.clone();
        let remote_rows = fetch_villages_for_province(&client, &rp.name, move |page, max_page| {
            pb_fetch.set_message(format!("Fetching {prov_name} page {page}/{max_page}"));
        })
        .await?;

        // Resolve each row's sub_district_id first so we load every existing village in those
        // sub-districts (even if a regency was reassigned between provinces).
        let mut p_stats = SyncStats {
            fetched: remote_rows.len(),
            ..Default::default()
        };
        let mut resolved_rows = Vec::with_capacity(remote_rows.len());
        let mut target_sub_ids: HashSet<Uuid> = HashSet::new();
        for row in remote_rows {
            let min_code = row.state_ministry_code.as_deref().map(str::trim);
            let sub_code = min_code.and_then(ministry_parent_code);
            let reg_code = sub_code.as_deref().and_then(ministry_parent_code);
            let regency_type_id = regency_types.for_label(&row.regency_type_label);

            let sub_district_id = sub_code
                .as_deref()
                .and_then(|c| sub_by_ministry_code.get(c).copied())
                .or_else(|| {
                    let regency = regency_index.resolve(
                        province.id,
                        regency_type_id,
                        &row.regency_name,
                        reg_code.as_deref(),
                    )?;
                    let sd_key = normalize_key(&row.sub_district_name);
                    let sd_stripped = strip_parenthetical(&row.sub_district_name);
                    sub_by_regency_and_name
                        .get(&(regency.id, sd_key))
                        .copied()
                        .or_else(|| sub_by_regency_and_name.get(&(regency.id, sd_stripped)).copied())
                });

            if let Some(sd_id) = sub_district_id {
                target_sub_ids.insert(sd_id);
                resolved_rows.push((sd_id, row));
            } else {
                p_stats.skipped += 1;
            }
        }

        let target_ids: Vec<Uuid> = target_sub_ids.into_iter().collect();
        let mut existing_villages = Vec::new();
        for chunk in target_ids.chunks(1000) {
            let batch = villages::Entity::find()
                .filter(villages::Column::DeletedAt.is_null())
                .filter(villages::Column::SubDistrictId.is_in(chunk.to_vec()))
                .all(db)
                .await?;
            existing_villages.extend(batch);
        }

        // Index existing villages scoped by sub_district_id to prevent duplicates inside the same sub-district.
        let mut by_sub_and_name: HashMap<(Uuid, String), villages::Model> = HashMap::new();
        let mut by_sub_and_min_code: HashMap<(Uuid, String), villages::Model> = HashMap::new();
        let mut seen_sub_and_name: HashSet<(Uuid, String)> = HashSet::new();
        let mut seen_sub_and_min_code: HashSet<(Uuid, String)> = HashSet::new();

        for v in existing_villages {
            let name_key = normalize_key(&v.name);
            let stripped = strip_parenthetical(&v.name);
            seen_sub_and_name.insert((v.sub_district_id, name_key.clone()));
            by_sub_and_name
                .entry((v.sub_district_id, name_key.clone()))
                .and_modify(|curr| {
                    if curr.state_ministry_code.is_none() && v.state_ministry_code.is_some() {
                        *curr = v.clone();
                    }
                })
                .or_insert_with(|| v.clone());
            if !stripped.is_empty() && stripped != name_key {
                by_sub_and_name
                    .entry((v.sub_district_id, stripped))
                    .or_insert_with(|| v.clone());
            }
            if let Some(mc) = v.state_ministry_code.as_deref() {
                let c = mc.trim();
                if !c.is_empty() {
                    seen_sub_and_min_code.insert((v.sub_district_id, c.to_string()));
                    by_sub_and_min_code
                        .entry((v.sub_district_id, c.to_string()))
                        .or_insert_with(|| v.clone());
                }
            }
        }

        let txn = db.begin().await?;

        for (sub_district_id, row) in resolved_rows {
            let min_code = row.state_ministry_code.as_deref().map(str::trim);

            let name_key = normalize_key(&row.name);
            let stripped_name = strip_parenthetical(&row.name);

            // Prevent duplicate within the same sub-district by matching ministry code first, then name.
            let existing_match = min_code
                .and_then(|c| by_sub_and_min_code.get(&(sub_district_id, c.to_string())))
                .or_else(|| by_sub_and_name.get(&(sub_district_id, name_key.clone())))
                .or_else(|| {
                    if !stripped_name.is_empty() && stripped_name != name_key {
                        by_sub_and_name.get(&(sub_district_id, stripped_name.clone()))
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
                        .state_ministry_code
                        .as_deref()
                        .map(str::trim)
                        .unwrap_or("");
                    if current != mc {
                        active.state_ministry_code = Set(Some(mc.to_string()));
                        changed = true;
                    }
                }
                if !row.postal_code.is_empty() {
                    if found.code.trim().is_empty() {
                        active.code = Set(row.postal_code.clone());
                        changed = true;
                    }
                    if found
                        .state_post_department_code
                        .as_deref()
                        .map(str::trim)
                        .unwrap_or("")
                        .is_empty()
                    {
                        active.state_post_department_code = Set(Some(row.postal_code.clone()));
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
                    by_sub_and_name.insert((sub_district_id, name_key), updated.clone());
                    if let Some(mc) = min_code {
                        by_sub_and_min_code.insert((sub_district_id, mc.to_string()), updated);
                    }
                    p_stats.updated += 1;
                } else {
                    p_stats.unchanged += 1;
                }
                continue;
            }

            // Guard against duplicates inside the same sub-district during this sync run.
            if seen_sub_and_name.contains(&(sub_district_id, name_key.clone()))
                || min_code
                    .map(|c| seen_sub_and_min_code.contains(&(sub_district_id, c.to_string())))
                    .unwrap_or(false)
            {
                p_stats.duplicates_prevented += 1;
                continue;
            }

            let slug = slugify_kebab(&format!(
                "{} {} {} {}",
                rp.name, row.regency_name, row.sub_district_name, row.name
            ));
            let inserted = villages::ActiveModel {
                id: Set(Uuid::now_v7()),
                code: Set(row.postal_code.clone()),
                name: Set(row.name.clone()),
                sub_district_id: Set(sub_district_id),
                slug: Set(Some(slug)),
                alt_slug: Set(None),
                state_ministry_code: Set(row.state_ministry_code.clone()),
                state_post_department_code: Set(Some(row.postal_code.clone())),
                state_ministry_name: Set(Some(row.name.to_uppercase())),
                dikti_name: Set(None),
                dikti_code: Set(None),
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

            seen_sub_and_name.insert((sub_district_id, name_key.clone()));
            by_sub_and_name.insert((sub_district_id, name_key), inserted.clone());
            if let Some(mc) = min_code {
                seen_sub_and_min_code.insert((sub_district_id, mc.to_string()));
                by_sub_and_min_code.insert((sub_district_id, mc.to_string()), inserted);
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
    total.print_summary("Villages", opts.dry_run);
    reporter.complete("Village sync finished", Some(total.to_json(opts.dry_run)));
    Ok(())
}

#[async_trait]
impl Task for SyncVillagesTask {
    fn name(&self) -> &str {
        "location:sync-villages"
    }

    fn description(&self) -> &str {
        "Sync location.villages from nomor.net, preventing duplicates within the same sub-district (--dry-run, --province=<name>)"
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
