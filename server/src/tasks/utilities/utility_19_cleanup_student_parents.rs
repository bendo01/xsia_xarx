use std::collections::{BTreeSet, HashMap, HashSet};
use std::time::Duration;

use chrono::{Local, Utc};
use indicatif::{ProgressBar, ProgressStyle};
use salvo::async_trait;
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, Condition, DatabaseConnection, EntityTrait,
    IntoActiveModel, PaginatorTrait, QueryFilter, TransactionTrait,
};
use uuid::Uuid;

use crate::models::academic::candidate::master::candidates as Candidate;
use crate::models::academic::lecturer::master::lecturers as Lecturer;
use crate::models::academic::student::master::students as Student;
use crate::models::auth::user as AuthUser;
use crate::models::institution::master::employees as Employee;
use crate::models::person::master::family_card as PersonFamilyCard;
use crate::models::person::master::family_card_member as PersonFamilyCardMember;
use crate::models::person::master::individual as PersonIndividual;
use crate::tasks::Task;
use crate::tasks::progress::TaskProgress;

const DEFAULT_FAMILY_CARD_CODE: &str = "0000000000000000";
const BATCH_SIZE: usize = 200;

fn spinner(msg: &'static str) -> ProgressBar {
    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::default_spinner()
            .template("    {spinner:.cyan} {msg} [{elapsed_precise}]")
            .unwrap_or_else(|_| ProgressStyle::default_spinner()),
    );
    pb.set_message(msg);
    pb.enable_steady_tick(Duration::from_millis(100));
    pb
}

fn has_real_card_code(code: Option<&str>) -> bool {
    code.map(str::trim)
        .is_some_and(|c| !c.is_empty() && c != DEFAULT_FAMILY_CARD_CODE)
}

fn has_real_nik(code: &str) -> bool {
    let trimmed = code.trim();
    !trimmed.is_empty() && !trimmed.starts_with("NONIK-")
}

pub struct CleanupStudentParentsTask;

#[async_trait]
impl Task for CleanupStudentParentsTask {
    fn name(&self) -> &str {
        "utility:cleanup-student-parents"
    }

    fn description(&self) -> &str {
        "Soft-deletes duplicate student family_cards (same individual_id), duplicate family_card_members \
         (same individual_id + relative_type_id), and orphaned NONIK-* parent individuals left behind by \
         duplicates. Use --dry-run to preview without modifying data."
    }

    async fn run(
        &self,
        db: &DatabaseConnection,
        args: &[String],
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.run_with_progress(db, args, &TaskProgress::noop(self.name())).await
    }

    async fn run_with_progress(
        &self,
        db: &DatabaseConnection,
        args: &[String],
        reporter: &TaskProgress,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let dry_run = args.iter().any(|a| a == "--dry-run");
        if dry_run {
            println!("==> [DRY-RUN] No changes will be written to the database.");
        }
        println!("==> Starting CleanupStudentParents task...");

        // Phase 1: Deduplicate family_cards per individual_id
        reporter.info(
            Some("family_cards"),
            Some(10),
            if dry_run {
                "[DRY-RUN] Scanning duplicate family_cards..."
            } else {
                "Deduplicating family_cards per student..."
            },
        );
        let (cards_deleted, members_repointed) = cleanup_duplicate_family_cards(db, dry_run).await?;
        reporter.stage_done(
            "family_cards",
            40,
            format!("Duplicate family_cards: {cards_deleted} (members repointed: {members_repointed})"),
            Some(serde_json::json!({
                "dry_run": dry_run,
                "cards_deleted": cards_deleted,
                "members_repointed": members_repointed,
            })),
        );

        // Phase 2: Deduplicate family_card_members per (individual_id, relative_type_id)
        reporter.info(
            Some("family_card_members"),
            Some(45),
            if dry_run {
                "[DRY-RUN] Scanning duplicate family_card_members..."
            } else {
                "Deduplicating family_card_members per (student, relative_type)..."
            },
        );
        let (members_deleted, deleted_member_ids, candidate_orphans) = cleanup_duplicate_members(db, dry_run).await?;
        reporter.stage_done(
            "family_card_members",
            75,
            format!("Duplicate family_card_members: {members_deleted}"),
            Some(serde_json::json!({
                "dry_run": dry_run,
                "members_deleted": members_deleted,
                "orphan_candidates": candidate_orphans.len(),
            })),
        );

        // Phase 3: Soft-delete orphaned NONIK-* parent individuals released in Phase 2
        reporter.info(
            Some("orphan_parents"),
            Some(80),
            if dry_run {
                "[DRY-RUN] Scanning orphaned NONIK-* parent individuals..."
            } else {
                "Cleaning up orphaned NONIK-* parent individuals..."
            },
        );
        let parents_deleted =
            cleanup_orphaned_nonik_parents(db, &candidate_orphans, &deleted_member_ids, dry_run).await?;

        println!();
        println!("==> Task complete.");
        println!("    Duplicate family_cards soft-deleted       : {cards_deleted}");
        println!("    Members repointed to kept family_card     : {members_repointed}");
        println!("    Duplicate family_card_members soft-deleted: {members_deleted}");
        println!("    Orphaned NONIK-* parents soft-deleted     : {parents_deleted}");
        if dry_run {
            println!("    [DRY-RUN] No rows were actually modified.");
        }

        reporter.complete(
            format!(
                "Cleanup complete (dry_run={dry_run}): {cards_deleted} cards, {members_deleted} members, {parents_deleted} orphaned NONIK-* parents"
            ),
            Some(serde_json::json!({
                "dry_run": dry_run,
                "cards_deleted": cards_deleted,
                "members_repointed": members_repointed,
                "members_deleted": members_deleted,
                "parents_deleted": parents_deleted,
            })),
        );
        Ok(())
    }
}

/// Phase 1: keeps one active `family_cards` row per `individual_id`, repointing
/// active members from duplicate cards onto the kept card and soft-deleting the extras.
async fn cleanup_duplicate_family_cards(
    db: &DatabaseConnection,
    dry_run: bool,
) -> Result<(usize, usize), Box<dyn std::error::Error>> {
    let sp = spinner("Loading active family_cards...");
    let cards = PersonFamilyCard::Entity::find()
        .filter(PersonFamilyCard::Column::DeletedAt.is_null())
        .filter(PersonFamilyCard::Column::IndividualId.is_not_null())
        .all(db)
        .await?;
    let members = PersonFamilyCardMember::Entity::find()
        .filter(PersonFamilyCardMember::Column::DeletedAt.is_null())
        .all(db)
        .await?;
    sp.finish_and_clear();

    let mut members_by_card: HashMap<Uuid, Vec<PersonFamilyCardMember::Model>> = HashMap::new();
    for m in members {
        members_by_card.entry(m.family_card_id).or_default().push(m);
    }

    let mut cards_by_owner: HashMap<Uuid, Vec<PersonFamilyCard::Model>> = HashMap::new();
    for c in cards {
        if let Some(owner_id) = c.individual_id {
            if !owner_id.is_nil() {
                cards_by_owner.entry(owner_id).or_default().push(c);
            }
        }
    }

    let mut repoint_plan: Vec<(PersonFamilyCardMember::Model, Uuid)> = Vec::new();
    let mut cards_to_delete: Vec<PersonFamilyCard::Model> = Vec::new();

    for (_owner, mut group) in cards_by_owner {
        if group.len() <= 1 {
            continue;
        }
        group.sort_by(|a, b| {
            let a_real = has_real_card_code(a.code.as_deref());
            let b_real = has_real_card_code(b.code.as_deref());
            let a_cnt = members_by_card.get(&a.id).map_or(0, Vec::len);
            let b_cnt = members_by_card.get(&b.id).map_or(0, Vec::len);
            b_real
                .cmp(&a_real)
                .then_with(|| b_cnt.cmp(&a_cnt))
                .then_with(|| b.updated_at.cmp(&a.updated_at))
                .then_with(|| b.created_at.cmp(&a.created_at))
                .then_with(|| b.id.cmp(&a.id))
        });

        let kept = group.remove(0);
        for dup in group {
            if let Some(ms) = members_by_card.remove(&dup.id) {
                for m in ms {
                    repoint_plan.push((m, kept.id));
                }
            }
            cards_to_delete.push(dup);
        }
    }

    println!(
        "    Phase 1: found {} duplicate family_card(s), {} member(s) to repoint",
        cards_to_delete.len(),
        repoint_plan.len()
    );
    if dry_run || (cards_to_delete.is_empty() && repoint_plan.is_empty()) {
        return Ok((cards_to_delete.len(), repoint_plan.len()));
    }

    let now = Local::now().naive_local();
    let now_tz = Utc::now().fixed_offset();
    let repoint_count = repoint_plan.len();
    let card_count = cards_to_delete.len();

    let mut repoint_iter = repoint_plan.into_iter().peekable();
    while repoint_iter.peek().is_some() {
        let txn = db.begin().await?;
        for (m, kept_card_id) in repoint_iter.by_ref().take(BATCH_SIZE) {
            let mut active = m.into_active_model();
            active.family_card_id = Set(kept_card_id);
            active.updated_at = Set(Some(now));
            active.update(&txn).await?;
        }
        txn.commit().await?;
    }

    let mut card_iter = cards_to_delete.into_iter().peekable();
    while card_iter.peek().is_some() {
        let txn = db.begin().await?;
        for c in card_iter.by_ref().take(BATCH_SIZE) {
            let mut active = c.into_active_model();
            active.deleted_at = Set(Some(now_tz));
            active.updated_at = Set(Some(now));
            active.update(&txn).await?;
        }
        txn.commit().await?;
    }

    Ok((card_count, repoint_count))
}

/// Phase 2: keeps one active `family_card_members` row per `(individual_id, relative_type_id)`
/// and soft-deletes the extras. Returns `(deleted_count, deleted_member_ids, candidate_orphan_relative_ids)`.
async fn cleanup_duplicate_members(
    db: &DatabaseConnection,
    dry_run: bool,
) -> Result<(usize, HashSet<Uuid>, BTreeSet<Uuid>), Box<dyn std::error::Error>> {
    let sp = spinner("Loading active family_card_members...");
    let members = PersonFamilyCardMember::Entity::find()
        .filter(PersonFamilyCardMember::Column::DeletedAt.is_null())
        .all(db)
        .await?;
    let active_card_ids: HashSet<Uuid> = PersonFamilyCard::Entity::find()
        .filter(PersonFamilyCard::Column::DeletedAt.is_null())
        .all(db)
        .await?
        .into_iter()
        .map(|c| c.id)
        .collect();
    let active_individuals: HashMap<Uuid, String> = PersonIndividual::Entity::find()
        .filter(PersonIndividual::Column::DeletedAt.is_null())
        .all(db)
        .await?
        .into_iter()
        .map(|i| (i.id, i.code))
        .collect();
    sp.finish_and_clear();

    let mut grouped: HashMap<(Uuid, Uuid), Vec<PersonFamilyCardMember::Model>> = HashMap::new();
    for m in members {
        grouped.entry((m.individual_id, m.relative_type_id)).or_default().push(m);
    }

    let mut to_delete: Vec<PersonFamilyCardMember::Model> = Vec::new();
    let mut deleted_member_ids: HashSet<Uuid> = HashSet::new();
    let mut candidate_orphans: BTreeSet<Uuid> = BTreeSet::new();

    for (_key, mut group) in grouped {
        if group.len() <= 1 {
            continue;
        }
        group.sort_by(|a, b| {
            let a_ind = active_individuals.get(&a.relative_id);
            let b_ind = active_individuals.get(&b.relative_id);
            let a_active = a_ind.is_some();
            let b_active = b_ind.is_some();
            let a_nik = a_ind.is_some_and(|code| has_real_nik(code));
            let b_nik = b_ind.is_some_and(|code| has_real_nik(code));
            let a_card = active_card_ids.contains(&a.family_card_id);
            let b_card = active_card_ids.contains(&b.family_card_id);

            b_active
                .cmp(&a_active)
                .then_with(|| b_nik.cmp(&a_nik))
                .then_with(|| b_card.cmp(&a_card))
                .then_with(|| b.updated_at.cmp(&a.updated_at))
                .then_with(|| b.created_at.cmp(&a.created_at))
                .then_with(|| b.id.cmp(&a.id))
        });

        let _kept = group.remove(0);
        for dup in group {
            deleted_member_ids.insert(dup.id);
            candidate_orphans.insert(dup.relative_id);
            to_delete.push(dup);
        }
    }

    println!(
        "    Phase 2: found {} duplicate family_card_member(s) ({} candidate parent individual(s))",
        to_delete.len(),
        candidate_orphans.len()
    );
    if dry_run || to_delete.is_empty() {
        return Ok((to_delete.len(), deleted_member_ids, candidate_orphans));
    }

    let now = Local::now().naive_local();
    let now_tz = Utc::now().fixed_offset();
    let deleted = to_delete.len();

    let mut iter = to_delete.into_iter().peekable();
    while iter.peek().is_some() {
        let txn = db.begin().await?;
        for m in iter.by_ref().take(BATCH_SIZE) {
            let mut active = m.into_active_model();
            active.deleted_at = Set(Some(now_tz));
            active.updated_at = Set(Some(now));
            active.update(&txn).await?;
        }
        txn.commit().await?;
    }

    Ok((deleted, deleted_member_ids, candidate_orphans))
}

/// Phase 3: soft-deletes active `NONIK-*` individuals from `candidates` that are no longer
/// referenced by any active family card, member, student, lecturer, employee, candidate, or user.
async fn cleanup_orphaned_nonik_parents(
    db: &DatabaseConnection,
    candidates: &BTreeSet<Uuid>,
    deleted_member_ids: &HashSet<Uuid>,
    dry_run: bool,
) -> Result<usize, Box<dyn std::error::Error>> {
    if candidates.is_empty() {
        return Ok(0);
    }

    let ids: Vec<Uuid> = candidates.iter().copied().collect();
    let individuals = PersonIndividual::Entity::find()
        .filter(PersonIndividual::Column::Id.is_in(ids))
        .filter(PersonIndividual::Column::DeletedAt.is_null())
        .all(db)
        .await?;

    let mut orphans = Vec::new();
    for ind in individuals {
        if !ind.code.trim().starts_with("NONIK-") {
            continue;
        }
        let id = ind.id;

        let mut member_query = PersonFamilyCardMember::Entity::find()
            .filter(PersonFamilyCardMember::Column::DeletedAt.is_null())
            .filter(
                Condition::any()
                    .add(PersonFamilyCardMember::Column::RelativeId.eq(id))
                    .add(PersonFamilyCardMember::Column::IndividualId.eq(id)),
            );
        if dry_run && !deleted_member_ids.is_empty() {
            let skip_ids: Vec<Uuid> = deleted_member_ids.iter().copied().collect();
            member_query = member_query
                .filter(PersonFamilyCardMember::Column::Id.is_not_in(skip_ids));
        }
        let in_members = member_query.count(db).await?;
        if in_members > 0 {
            continue;
        }
        if PersonFamilyCard::Entity::find()
            .filter(PersonFamilyCard::Column::DeletedAt.is_null())
            .filter(PersonFamilyCard::Column::IndividualId.eq(id))
            .count(db)
            .await?
            > 0
        {
            continue;
        }
        if Student::Entity::find()
            .filter(Student::Column::DeletedAt.is_null())
            .filter(Student::Column::IndividualId.eq(id))
            .count(db)
            .await?
            > 0
            || Lecturer::Entity::find()
                .filter(Lecturer::Column::DeletedAt.is_null())
                .filter(Lecturer::Column::IndividualId.eq(id))
                .count(db)
                .await?
                > 0
            || Employee::Entity::find()
                .filter(Employee::Column::DeletedAt.is_null())
                .filter(Employee::Column::IndividualId.eq(id))
                .count(db)
                .await?
                > 0
            || AuthUser::Entity::find()
                .filter(AuthUser::Column::DeletedAt.is_null())
                .filter(AuthUser::Column::IndividualId.eq(id))
                .count(db)
                .await?
                > 0
            || Candidate::Entity::find()
                .filter(Candidate::Column::DeletedAt.is_null())
                .filter(Candidate::Column::IndividualId.eq(id))
                .count(db)
                .await?
                > 0
        {
            continue;
        }
        orphans.push(ind);
    }

    println!("    Phase 3: found {} orphaned NONIK-* parent individual(s)", orphans.len());
    if dry_run || orphans.is_empty() {
        return Ok(orphans.len());
    }

    let now = Local::now().naive_local();
    let now_tz = Utc::now().fixed_offset();
    let count = orphans.len();

    let mut iter = orphans.into_iter().peekable();
    while iter.peek().is_some() {
        let txn = db.begin().await?;
        for ind in iter.by_ref().take(BATCH_SIZE) {
            let mut active = ind.into_active_model();
            active.deleted_at = Set(Some(now_tz));
            active.updated_at = Set(Some(now));
            active.update(&txn).await?;
        }
        txn.commit().await?;
    }

    Ok(count)
}
