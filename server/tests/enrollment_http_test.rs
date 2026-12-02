//! KRS enrollment end to end: `GET detail-activities/offerings/{activity_id}`, `POST detail-activities` and
//! `DELETE detail-activities/{id}` through the real router with its RBAC guard, as a real student user.
//!
//! Every semester in the database is locked, so the test adds an open semester of its own for the student (a copy of
//! one of their semesters with the same unit activity) and enrolls only there, plus a copy of one offered class with
//! no seats for the full-class rule. No real record is changed. Every scenario is checked and collected, then the
//! semester, every course row on it and the class copy are deleted, and only then does
//! the test fail if any check failed. When no suitable student is found it says so and passes.
//! Run it with `cargo test --test enrollment_http_test -- --ignored --nocapture`. Student data is never printed.

use std::collections::HashSet;

use chrono::Utc;
use salvo::prelude::*;
use salvo::test::{ResponseExt, TestClient};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DatabaseConnection, DbBackend, EntityTrait, IntoActiveModel,
    PaginatorTrait, QueryFilter, QuerySelect, Set, Statement,
};
use serde_json::{Value, json};
use uuid::Uuid;
use xsia_xarx::config::jwt::{JwtConfig, create_token};
use xsia_xarx::controllers;
use xsia_xarx::controllers::academic::student::campaign::detail_activities::MAX_ACTIVITY_CREDITS;
use xsia_xarx::db::connect_db;
use xsia_xarx::dtos::academic::student::campaign::detail_activities::{OfferingResponse, OfferingsResponse};
use xsia_xarx::models::academic::campaign::transaction::teaches;
use xsia_xarx::models::academic::course::master::courses;
use xsia_xarx::models::academic::student::campaign::{detail_activities, student_activities};
use xsia_xarx::models::auth::role;
use xsia_xarx::services::enrollment;

const BASE: &str = "http://127.0.0.1:5800/api/v1/academic/student/campaign/detail-activities";
const STUDENT_ROLEABLE_TYPE: &str = "App\\Models\\Academic\\Student\\Master\\Student";

struct InjectDb(DatabaseConnection);

#[salvo::async_trait]
impl Handler for InjectDb {
    async fn handle(&self, req: &mut Request, depot: &mut Depot, res: &mut Response, ctrl: &mut FlowCtrl) {
        depot.insert_typed::<DatabaseConnection>(self.0.clone());
        ctrl.call_next(req, depot, res).await;
    }
}

/// Conditions that make a user's active role the given role (the rules `RbacGuard` applies)
const ACTIVE_ROLE: &str = "u.is_active AND u.deleted_at IS NULL AND r.deleted_at IS NULL AND r.user_id IS NOT NULL \
    AND (u.current_role_id = r.id OR ((u.current_role_id IS NULL OR u.current_role_id = '00000000-0000-0000-0000-000000000000') \
    AND (SELECT count(*) FROM auth.roles x WHERE x.user_id = u.id AND x.deleted_at IS NULL) = 1))";

/// The uuid columns `columns` of every row `sql` returns
async fn rows(db: &DatabaseConnection, sql: &str, columns: &[&str]) -> Vec<Vec<Uuid>> {
    db.query_all_raw(Statement::from_string(DbBackend::Postgres, sql.to_owned()))
        .await
        .expect("query")
        .iter()
        .filter_map(|row| columns.iter().map(|c| row.try_get::<Uuid>("", c).ok()).collect())
        .collect()
}

struct Reply {
    status: u16,
    body: String,
}

impl Reply {
    fn json(&self) -> Value {
        serde_json::from_str(&self.body).unwrap_or(Value::Null)
    }

    fn offerings(&self) -> Option<OfferingsResponse> {
        serde_json::from_str(&self.body).ok()
    }

    fn id(&self) -> Option<Uuid> {
        self.json().get("id")?.as_str().and_then(|s| Uuid::parse_str(s).ok())
    }

    fn brief(&self) -> String {
        format!("{} {}", self.status, self.body.chars().take(200).collect::<String>())
    }
}

struct Client<'a> {
    service: &'a Service,
    token: Option<String>,
}

impl Client<'_> {
    async fn send(&self, request: salvo::test::RequestBuilder) -> Reply {
        let request = match &self.token {
            Some(token) => request.add_header("authorization", format!("Bearer {token}"), true),
            None => request,
        };
        let mut res = request.send(self.service).await;
        Reply { status: res.status_code.map_or(0, |s| s.as_u16()), body: res.take_string().await.unwrap_or_default() }
    }

    async fn offerings(&self, activity_id: Uuid) -> Reply {
        self.send(TestClient::get(format!("{BASE}/offerings/{activity_id}"))).await
    }

    async fn take(&self, activity_id: Uuid, class: &(teaches::Model, courses::Model)) -> Reply {
        self.take_with(json!({ "activity_id": activity_id, "teach_id": class.0.id, "course_id": class.1.id })).await
    }

    async fn take_with(&self, body: Value) -> Reply {
        self.send(TestClient::post(BASE).json(&body)).await
    }

    async fn drop_row(&self, detail_id: Uuid) -> Reply {
        self.send(TestClient::delete(format!("{BASE}/{detail_id}"))).await
    }
}

struct Run {
    failures: Vec<String>,
}

impl Run {
    fn check(&mut self, scenario: &str, ok: bool, detail: impl FnOnce() -> String) {
        if ok {
            println!("  ok    {scenario}");
        } else {
            let detail = detail();
            println!("  FAIL  {scenario}: {detail}");
            self.failures.push(format!("{scenario}: {detail}"));
        }
    }

    fn skip(&self, scenario: &str, why: &str) {
        println!("  skip  {scenario}: {why}");
    }
}

async fn seats(db: &DatabaseConnection, teach_id: Uuid) -> u64 {
    detail_activities::Entity::find()
        .filter(detail_activities::Column::TeachId.eq(teach_id))
        .filter(detail_activities::Column::DeletedAt.is_null())
        .count(db)
        .await
        .expect("seat count")
}

fn find(offerings: &OfferingsResponse, teach_id: Uuid) -> Option<&OfferingResponse> {
    offerings.offerings.iter().find(|o| o.teach_id == teach_id)
}

/// The block code the offerings list gives a class, `Some(None)` when it may be taken
fn block_of(reply: &Reply, teach_id: Uuid) -> Option<Option<String>> {
    reply.offerings().and_then(|o| find(&o, teach_id).map(|row| row.block.clone()))
}

/// Classes of a semester a student could take right now: open, with a free seat and some credits
struct Picked {
    template: student_activities::Model,
    offered: Vec<(teaches::Model, courses::Model)>,
    a: (teaches::Model, courses::Model),
    /// Another class of A's course
    a2: Option<(teaches::Model, courses::Model)>,
    b: (teaches::Model, courses::Model),
}

async fn pick(db: &DatabaseConnection, template: student_activities::Model) -> Option<Picked> {
    let offered = enrollment::offered_classes(db, &template).await.expect("offered classes");
    let mut open = Vec::new();
    for class in &offered {
        let free = match class.0.max_member {
            Some(max) => seats(db, class.0.id).await < max.max(0) as u64,
            None => true,
        };
        if free && !class.0.is_lock.unwrap_or(false) && class.1.total_credit > 0.0 {
            open.push(class.clone());
        }
    }
    // Prefer an A whose course has a second open class, so the duplicate-course rule can be checked too
    let mut order: Vec<usize> = (0..open.len()).collect();
    order.sort_by_key(|&i| !open.iter().any(|o| o.1.id == open[i].1.id && o.0.id != open[i].0.id));
    for &i in &order {
        let a = &open[i];
        let Some(b) = open
            .iter()
            .find(|b| b.1.id != a.1.id && a.1.total_credit + b.1.total_credit < MAX_ACTIVITY_CREDITS)
        else {
            continue;
        };
        let a2 = open.iter().find(|o| o.1.id == a.1.id && o.0.id != a.0.id).cloned();
        return Some(Picked { template, offered: offered.clone(), a: a.clone(), a2, b: b.clone() });
    }
    None
}

#[tokio::test]
#[ignore]
async fn a_student_takes_and_drops_classes_end_to_end() {
    let db = connect_db().await.expect("Failed to connect to the database");
    let config = JwtConfig::from_env();
    let mut api = Router::with_path("api/v1").hoop(InjectDb(db.clone()));
    api = api.append(&mut controllers::api_routers());
    let service = Service::new(Router::new().push(api));

    // ── A student with a semester that offers at least two open classes ─────────────────────────────────────────────
    let candidates = rows(
        &db,
        &format!(
            "SELECT r.id AS c0, sa.id AS c1 FROM auth.roles r JOIN auth.users u ON u.id = r.user_id \
             JOIN academic_student_master.students s ON s.id = r.roleable_id AND s.deleted_at IS NULL \
             JOIN academic_student_campaign.student_activities sa ON sa.student_id = s.id AND sa.deleted_at IS NULL \
             WHERE r.roleable_type = '{STUDENT_ROLEABLE_TYPE}' AND {ACTIVE_ROLE} \
               AND (SELECT count(DISTINCT t.course_id) FROM academic_campaign_transaction.teaches t \
                    LEFT JOIN academic_campaign_transaction.teach_decrees d ON d.id = t.teach_decree_id AND d.deleted_at IS NULL \
                    WHERE t.deleted_at IS NULL AND NOT coalesce(t.is_lock, false) \
                      AND coalesce(t.activity_id, d.activity_id) = sa.unit_activity_id) >= 2 \
             ORDER BY sa.created_at DESC NULLS LAST LIMIT 20"
        ),
        &["c0", "c1"],
    )
    .await;
    let mut chosen = None;
    for ids in candidates {
        let template = student_activities::Entity::find_by_id(ids[1]).one(&db).await.expect("semester").expect("exists");
        if let Some(picked) = pick(&db, template).await {
            chosen = Some((ids[0], picked));
            break;
        }
    }
    let Some((role_id, picked)) = chosen else {
        println!("SKIPPED: no active student user with a semester offering two open classes");
        return;
    };
    let student_role = role::Entity::find_by_id(role_id).one(&db).await.expect("role").expect("role exists");
    let token = create_token(student_role.user_id.expect("a role with a user"), &config).expect("token");
    let student = Client { service: &service, token: Some(token) };
    let anonymous = Client { service: &service, token: None };
    let (a, b) = (&picked.a, &picked.b);
    let (credit_a, credit_b) = (a.1.total_credit, b.1.total_credit);

    // ── An open semester of the test's own ────────────────────────────────────────────────────────────────────────────
    let now = Utc::now().naive_utc();
    let template = &picked.template;
    let semester = student_activities::ActiveModel {
        id: Set(Uuid::now_v7()),
        name: Set(Some("enrollment_http_test".to_owned())),
        cumulative_index: Set(0.0),
        grand_cumulative_index: Set(0.0),
        total_credit: Set(Some(0.0)),
        grand_total_credit: Set(Some(0.0)),
        student_id: Set(template.student_id),
        unit_activity_id: Set(template.unit_activity_id),
        status_id: Set(template.status_id),
        resign_status_id: Set(template.resign_status_id),
        unit_id: Set(template.unit_id),
        is_lock: Set(Some(false)),
        created_at: Set(Some(now)),
        updated_at: Set(Some(now)),
        deleted_at: Set(None),
        sync_at: Set(None),
        created_by: Set(None),
        updated_by: Set(None),
        feeder_id: Set(None),
        finance_id: Set(None),
        finance_fee: Set(Some(0.0)),
    }
    .insert(&db)
    .await
    .expect("insert test semester");
    let sem = semester.id;
    println!("test semester created");

    // A class of B's course with no seats at all: a copy of B with `max_member` 0
    let mut full = b.0.clone();
    full.id = Uuid::now_v7();
    full.max_member = Some(0);
    full.is_lock = Some(false);
    full.feeder_id = None;
    let full = teaches::ActiveModel::from(full).reset_all().insert(&db).await.expect("insert full class");
    println!("full test class created");

    let mut run = Run { failures: vec![] };
    scenarios(&db, &mut run, &student, &anonymous, &picked, sem, full.id, credit_a, credit_b).await;

    // ── Clean up, then report ─────────────────────────────────────────────────────────────────────────────────────────
    detail_activities::Entity::delete_many()
        .filter(detail_activities::Column::ActivityId.eq(sem))
        .exec(&db)
        .await
        .expect("delete test course rows");
    student_activities::Entity::delete_by_id(sem).exec(&db).await.expect("delete test semester");
    teaches::Entity::delete_by_id(full.id).exec(&db).await.expect("delete full test class");
    let left_class = teaches::Entity::find_by_id(full.id).count(&db).await.expect("count");
    let left_rows = detail_activities::Entity::find().filter(detail_activities::Column::ActivityId.eq(sem)).count(&db).await.expect("count");
    let left_semester = student_activities::Entity::find_by_id(sem).count(&db).await.expect("count");
    run.check("cleanup", left_rows == 0 && left_semester == 0 && left_class == 0, || {
        format!("{left_rows} course rows, {left_semester} semester, {left_class} class left")
    });

    assert!(run.failures.is_empty(), "failed checks:\n{}", run.failures.join("\n"));
}

#[allow(clippy::too_many_arguments)]
async fn scenarios(
    db: &DatabaseConnection,
    run: &mut Run,
    student: &Client<'_>,
    anonymous: &Client<'_>,
    picked: &Picked,
    sem: Uuid,
    full_class: Uuid,
    credit_a: f64,
    credit_b: f64,
) {
    let (a, b) = (&picked.a, &picked.b);

    // 1. No token
    let reply = anonymous.offerings(sem).await;
    run.check("no token is refused", reply.status == 401, || reply.brief());

    // 2. The offered classes
    println!("offerings");
    let reply = student.offerings(sem).await;
    let list = reply.offerings();
    run.check("offerings answer", reply.status == 200 && list.is_some(), || reply.brief());
    if let Some(list) = &list {
        run.check("an open, empty semester", !list.locked && list.credits_taken == 0.0 && list.max_credits == MAX_ACTIVITY_CREDITS, || {
            format!("locked {}, taken {}, max {}", list.locked, list.credits_taken, list.max_credits)
        });
        let listed: HashSet<Uuid> = list.offerings.iter().map(|o| o.teach_id).collect();
        let expected: HashSet<Uuid> = picked.offered.iter().map(|c| c.0.id).chain([full_class]).collect();
        run.check("the same classes the enrollment service offers", listed == expected, || {
            format!("{} listed, {} expected", listed.len(), expected.len())
        });
        run.check("A and B can be taken", block_of(&reply, a.0.id) == Some(None) && block_of(&reply, b.0.id) == Some(None), || {
            format!("A {:?}, B {:?}", block_of(&reply, a.0.id), block_of(&reply, b.0.id))
        });
    }

    // A class with no free seat
    run.check("a class without seats reads FULL", block_of(&reply, full_class) == Some(Some("FULL".into())), || {
        format!("{:?}", block_of(&reply, full_class))
    });
    let reply_full = student.take_with(json!({ "activity_id": sem, "teach_id": full_class, "course_id": b.1.id })).await;
    run.check("a full class cannot be taken", reply_full.status == 409 && reply_full.body.contains("full"), || reply_full.brief());

    // 12. A locked class among the offered ones (optional)
    match picked.offered.iter().find(|c| c.0.is_lock.unwrap_or(false)) {
        Some(locked) => {
            run.check("a locked class reads CLASS_LOCKED", block_of(&reply, locked.0.id) == Some(Some("CLASS_LOCKED".into())), || {
                format!("{:?}", block_of(&reply, locked.0.id))
            });
            let taken = student.take(sem, locked).await;
            run.check("a locked class cannot be taken", taken.status == 409, || taken.brief());
        }
        None => run.skip("locked class", "no locked class among the offered ones"),
    }

    // 3. Taking A with forged fields: only the class is the student's choice
    println!("take");
    let seats_before = seats(db, a.0.id).await;
    let reply = student
        .take_with(json!({
            "activity_id": sem, "teach_id": a.0.id, "course_id": a.1.id,
            "mark": 100.0, "credit": 0.0, "grade_id": Uuid::new_v4(), "is_lock": true, "name": "x",
        }))
        .await;
    run.check("taking A", reply.status == 200 && reply.id().is_some(), || reply.brief());
    let Some(row_a) = reply.id() else { return };
    let stored = detail_activities::Entity::find_by_id(row_a).one(db).await.expect("row").expect("row exists");
    run.check(
        "forged fields are replaced by the server",
        stored.mark == Some(0.0)
            && stored.credit == Some(credit_a)
            && stored.is_lock == Some(false)
            && stored.grade_id == Some(Uuid::nil())
            && stored.name.as_deref() == Some(a.1.name.as_str())
            && stored.activity_id == sem
            && stored.teach_id == Some(a.0.id),
        || format!("mark {:?}, credit {:?}, lock {:?}, grade nil {}", stored.mark, stored.credit, stored.is_lock, stored.grade_id == Some(Uuid::nil())),
    );

    // 4. The list after taking A
    let reply = student.offerings(sem).await;
    if let Some(list) = reply.offerings() {
        run.check("credits taken count A", list.credits_taken == credit_a, || format!("{}", list.credits_taken));
        let count = find(&list, a.0.id).map(|o| o.enrolled_count);
        run.check("A has one more seat taken", count == Some(seats_before + 1), || format!("{count:?} after {seats_before}"));
        run.check("A reads ALREADY_ENROLLED", block_of(&reply, a.0.id) == Some(Some("ALREADY_ENROLLED".into())), || {
            format!("{:?}", block_of(&reply, a.0.id))
        });
        if let Some(a2) = &picked.a2 {
            run.check("another class of A's course reads DUPLICATE_COURSE", block_of(&reply, a2.0.id) == Some(Some("DUPLICATE_COURSE".into())), || {
                format!("{:?}", block_of(&reply, a2.0.id))
            });
        }
    } else {
        run.check("offerings after taking A", false, || reply.brief());
    }

    // 5. Taking A again, or A's course in another class
    let again = student.take(sem, a).await;
    run.check("taking A again is refused", again.status == 409, || again.brief());
    match &picked.a2 {
        Some(a2) => {
            let reply = student.take(sem, a2).await;
            run.check("taking A's course twice is refused", reply.status == 409, || reply.brief());
        }
        None => run.skip("duplicate course", "A's course has no second open class"),
    }

    // 6. Classes that are not offered for this semester
    let offered_ids: Vec<Uuid> = picked.offered.iter().map(|c| c.0.id).collect();
    let elsewhere = teaches::Entity::find()
        .filter(teaches::Column::DeletedAt.is_null())
        .filter(teaches::Column::IsLock.ne(true))
        .filter(teaches::Column::Id.is_not_in(offered_ids))
        .limit(1)
        .one(db)
        .await
        .expect("another class");
    match elsewhere {
        Some(class) => {
            let reply = student.take_with(json!({ "activity_id": sem, "teach_id": class.id, "course_id": class.course_id })).await;
            run.check("a class of another semester is refused", reply.status == 409, || reply.brief());
        }
        None => run.skip("class of another semester", "every class is offered here"),
    }
    let reply = student.take_with(json!({ "activity_id": sem, "teach_id": Uuid::new_v4(), "course_id": a.1.id })).await;
    run.check("an unknown class is refused", reply.status == 409, || reply.brief());

    // 7. Another student's semester and course row
    println!("another student");
    let other = rows(
        db,
        &format!(
            "SELECT d.id AS c0, sa.id AS c1 FROM academic_student_campaign.detail_activities d \
             JOIN academic_student_campaign.student_activities sa ON sa.id = d.activity_id AND sa.deleted_at IS NULL \
             WHERE d.deleted_at IS NULL AND sa.student_id <> '{}' LIMIT 1",
            picked.template.student_id
        ),
        &["c0", "c1"],
    )
    .await;
    match other.first() {
        Some(ids) => {
            let (their_row, their_semester) = (ids[0], ids[1]);
            let reply = student.offerings(their_semester).await;
            run.check("another student's offerings are not found", reply.status == 404, || reply.brief());
            let reply = student.take(their_semester, b).await;
            run.check("enrolling into another student's semester is refused", (400..500).contains(&reply.status), || reply.brief());
            let reply = student.drop_row(their_row).await;
            run.check("dropping another student's course is not found", reply.status == 404, || reply.brief());
            let intact = detail_activities::Entity::find_by_id(their_row).one(db).await.expect("row").is_some_and(|r| r.deleted_at.is_none());
            run.check("another student's course stays", intact, || "it was deleted".into());
        }
        None => run.skip("another student", "no course row of another student"),
    }

    // 8. Students never edit a course row
    let reply = student.send(TestClient::put(format!("{BASE}/{row_a}")).json(&json!({ "mark": 90.0 }))).await;
    run.check("editing a course row is forbidden", reply.status == 403, || reply.brief());
    let mark = detail_activities::Entity::find_by_id(row_a).one(db).await.expect("row").and_then(|r| r.mark);
    run.check("the mark is unchanged", mark == Some(0.0), || format!("{mark:?}"));

    // 9. The credit limit
    println!("credit limit");
    let filler_credit = MAX_ACTIVITY_CREDITS - credit_a - credit_b + 1.0;
    let filler = detail_activities::ActiveModel {
        id: Set(Uuid::now_v7()),
        mark: Set(Some(0.0)),
        credit: Set(Some(filler_credit)),
        grade_id: Set(Some(Uuid::nil())),
        course_id: Set(Uuid::new_v4()),
        activity_id: Set(sem),
        teach_id: Set(None),
        is_lock: Set(Some(false)),
        created_at: Set(Some(Utc::now().naive_utc())),
        updated_at: Set(Some(Utc::now().naive_utc())),
        deleted_at: Set(None),
        sync_at: Set(None),
        created_by: Set(None),
        updated_by: Set(None),
        feeder_id: Set(None),
        name: Set(Some("enrollment_http_test filler".to_owned())),
        feeder_grade_id: Set(Some(Uuid::nil())),
        curiculum_detail_sequence: Set(Some(0)),
    }
    .insert(db)
    .await
    .expect("insert filler row");
    let reply = student.offerings(sem).await;
    run.check("B reads CREDIT_LIMIT", block_of(&reply, b.0.id) == Some(Some("CREDIT_LIMIT".into())), || {
        format!("{:?}", block_of(&reply, b.0.id))
    });
    let reply = student.take(sem, b).await;
    run.check("taking B over the limit is refused", reply.status == 409, || reply.brief());
    detail_activities::Entity::delete_by_id(filler.id).exec(db).await.expect("delete filler row");

    // 10. Dropping A
    println!("drop");
    let reply = student.drop_row(row_a).await;
    run.check("dropping A", reply.status == 200, || reply.brief());
    let dropped = detail_activities::Entity::find_by_id(row_a).one(db).await.expect("row").is_some_and(|r| r.deleted_at.is_some());
    run.check("A's row is marked deleted", dropped, || "still active".into());
    let reply = student.offerings(sem).await;
    let taken = reply.offerings().map(|o| o.credits_taken);
    run.check("credits taken back to zero", taken == Some(0.0), || format!("{taken:?}"));
    run.check("A can be taken again", block_of(&reply, a.0.id) == Some(None), || format!("{:?}", block_of(&reply, a.0.id)));

    // 11. A locked semester
    println!("locked semester");
    let reply = student.take(sem, b).await;
    run.check("taking B", reply.status == 200 && reply.id().is_some(), || reply.brief());
    let row_b = reply.id();
    let mut semester = student_activities::Entity::find_by_id(sem).one(db).await.expect("semester").expect("exists").into_active_model();
    semester.is_lock = Set(Some(true));
    semester.update(db).await.expect("lock test semester");

    let reply = student.offerings(sem).await;
    match reply.offerings() {
        Some(list) => {
            run.check("the list says locked", list.locked, || "not locked".into());
            let all_locked = list.offerings.iter().all(|o| o.block.as_deref() == Some("LOCKED"));
            run.check("every class reads LOCKED", all_locked, || "some class may still be taken".into());
        }
        None => run.check("offerings of a locked semester", false, || reply.brief()),
    }
    let reply = student.take(sem, a).await;
    run.check("taking in a locked semester is refused", reply.status == 409, || reply.brief());
    if let Some(row_b) = row_b {
        let reply = student.drop_row(row_b).await;
        run.check("dropping in a locked semester is refused", reply.status == 409, || reply.brief());
        let kept = detail_activities::Entity::find_by_id(row_b).one(db).await.expect("row").is_some_and(|r| r.deleted_at.is_none());
        run.check("B stays in the locked semester", kept, || "it was dropped".into());
    }
}
