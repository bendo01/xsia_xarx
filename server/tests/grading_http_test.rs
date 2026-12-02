//! Grading end to end: the grade sheet (`teaches/{id}/grade-sheet`) and the rules the general endpoints now apply to
//! lecturers, through the real router with its RBAC guard, as real users.
//!
//! The test builds its own class: a copy of one of the lecturer's classes, the lecturer assigned to it, two test
//! semesters for two real students with a course row each in that class, and a test adviser link from a second
//! lecturer to the first student. No real record is changed. Every check is collected; everything the test made is
//! deleted, and only then does the test fail if any check failed. A scenario without suitable users is skipped.
//! Run it with `cargo test --test grading_http_test -- --ignored --nocapture`. Personal data is never printed.

use chrono::Utc;
use salvo::prelude::*;
use salvo::test::{ResponseExt, TestClient};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DatabaseConnection, DbBackend, EntityTrait, PaginatorTrait,
    QueryFilter, Set, Statement,
};
use serde_json::{Value, json};
use uuid::Uuid;
use xsia_xarx::config::jwt::{JwtConfig, create_token};
use xsia_xarx::controllers;
use xsia_xarx::db::connect_db;
use xsia_xarx::dtos::academic::campaign::transaction::grade_sheet::{GradeSheetResponse, SaveGradeSheetResponse};
use xsia_xarx::models::academic::campaign::transaction::{teach_evaluations, teach_lecturers, teaches};
use xsia_xarx::models::academic::student::adviser::counsellors;
use xsia_xarx::models::academic::student::campaign::{detail_activities, detail_activity_evaluation_components as components, student_activities};
use xsia_xarx::services::grading::{final_mark, grade_for_mark};

const API: &str = "http://127.0.0.1:5800/api/v1";
const LECTURER: &str = "App\\Models\\Academic\\Lecturer\\Master\\Lecturer";
const STUDENT: &str = "App\\Models\\Academic\\Student\\Master\\Student";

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
    fn brief(&self) -> String {
        format!("{} {}", self.status, self.body.chars().take(200).collect::<String>())
    }
    fn sheet(&self) -> Option<GradeSheetResponse> {
        serde_json::from_str(&self.body).ok()
    }
}

struct Caller<'a> {
    service: &'a Service,
    token: String,
}

impl Caller<'_> {
    async fn send(&self, request: salvo::test::RequestBuilder) -> Reply {
        let mut res = request.add_header("authorization", format!("Bearer {}", self.token), true).send(self.service).await;
        Reply { status: res.status_code.map_or(0, |s| s.as_u16()), body: res.take_string().await.unwrap_or_default() }
    }
    async fn get(&self, path: &str) -> Reply {
        self.send(TestClient::get(format!("{API}/{path}"))).await
    }
    async fn post(&self, path: &str, body: Value) -> Reply {
        self.send(TestClient::post(format!("{API}/{path}")).json(&body)).await
    }
    async fn put(&self, path: &str, body: Value) -> Reply {
        self.send(TestClient::put(format!("{API}/{path}")).json(&body)).await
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

/// What the test made, for the clean-up
#[derive(Default)]
struct Made {
    class: Option<Uuid>,
    assignment: Option<Uuid>,
    semesters: Vec<Uuid>,
    rows: Vec<Uuid>,
    adviser: Option<Uuid>,
}

#[tokio::test]
#[ignore]
async fn lecturers_grade_only_their_own_classes() {
    let db = connect_db().await.expect("Failed to connect to the database");
    let config = JwtConfig::from_env();
    let mut api = Router::with_path("api/v1").hoop(InjectDb(db.clone()));
    api = api.append(&mut controllers::api_routers());
    let service = Service::new(Router::new().push(api));
    let caller = |user: Uuid| Caller { service: &service, token: create_token(user, &config).expect("token") };

    // Two lecturers with an active lecturer role; the first teaches at least one class
    let lecturers = rows(
        &db,
        &format!(
            "SELECT u.id AS c0, r.roleable_id AS c1, (SELECT tl.teach_id FROM academic_campaign_transaction.teach_lecturers tl \
                JOIN academic_campaign_transaction.teaches t ON t.id = tl.teach_id AND t.deleted_at IS NULL \
                WHERE tl.lecturer_id = r.roleable_id AND tl.deleted_at IS NULL LIMIT 1) AS c2 \
             FROM auth.roles r JOIN auth.users u ON u.id = r.user_id \
             WHERE r.roleable_type = '{LECTURER}' AND {ACTIVE_ROLE} \
               AND EXISTS (SELECT 1 FROM academic_campaign_transaction.teach_lecturers tl WHERE tl.lecturer_id = r.roleable_id AND tl.deleted_at IS NULL) \
             LIMIT 2"
        ),
        &["c0", "c1", "c2"],
    )
    .await;
    let [lecturer, other] = lecturers.as_slice() else {
        println!("SKIPPED: fewer than two active lecturer users with classes");
        return;
    };
    let (lecturer_user, lecturer_id, template_class) = (lecturer[0], lecturer[1], lecturer[2]);
    let (other_user, other_id) = (other[0], other[1]);
    let picked = rows(
        &db,
        "SELECT sa.id AS c0 FROM academic_student_campaign.student_activities sa \
         JOIN academic_student_master.students s ON s.id = sa.student_id AND s.deleted_at IS NULL \
         WHERE sa.deleted_at IS NULL ORDER BY sa.created_at DESC NULLS LAST LIMIT 40",
        &["c0"],
    )
    .await;
    let mut semesters: Vec<student_activities::Model> = Vec::new();
    for id in picked {
        let semester = student_activities::Entity::find_by_id(id[0]).one(&db).await.expect("semester").expect("exists");
        if semesters.iter().all(|s| s.student_id != semester.student_id) {
            semesters.push(semester);
        }
        if semesters.len() == 2 {
            break;
        }
    }
    if semesters.len() < 2 {
        println!("SKIPPED: fewer than two students with a semester");
        return;
    }
    let student_user = rows(
        &db,
        &format!("SELECT u.id AS c0 FROM auth.roles r JOIN auth.users u ON u.id = r.user_id WHERE r.roleable_type = '{STUDENT}' AND {ACTIVE_ROLE} LIMIT 1"),
        &["c0"],
    )
    .await;

    // ── The test's own class ────────────────────────────────────────────────────────────────────────────────────────
    let now = Utc::now().naive_utc();
    let mut made = Made::default();
    let template = teaches::Entity::find_by_id(template_class).one(&db).await.expect("class").expect("exists");
    let mut class = template.clone();
    class.id = Uuid::now_v7();
    class.is_lock = Some(false);
    class.feeder_id = None;
    class.name = Some("grading_http_test".to_owned());
    let class = teaches::ActiveModel::from(class).reset_all().insert(&db).await.expect("insert class");
    made.class = Some(class.id);
    let assignment = teach_lecturers::ActiveModel {
        id: Set(Uuid::now_v7()),
        name: Set(Some("grading_http_test".to_owned())),
        planning: Set(16),
        realization: Set(0),
        credit: Set(None),
        is_lecturer_home_base: Set(false),
        lecturer_id: Set(lecturer_id),
        teach_id: Set(class.id),
        created_at: Set(Some(now)),
        updated_at: Set(Some(now)),
        deleted_at: Set(None),
        sync_at: Set(None),
        created_by: Set(None),
        updated_by: Set(None),
        feeder_id: Set(None),
    }
    .insert(&db)
    .await
    .expect("assign lecturer");
    made.assignment = Some(assignment.id);
    for template in &semesters {
        let mut semester = template.clone();
        semester.id = Uuid::now_v7();
        semester.name = Some("grading_http_test".to_owned());
        semester.is_lock = Some(false);
        semester.feeder_id = None;
        let semester = student_activities::ActiveModel::from(semester).reset_all().insert(&db).await.expect("insert semester");
        made.semesters.push(semester.id);
        let row = detail_activities::ActiveModel {
            id: Set(Uuid::now_v7()),
            mark: Set(Some(0.0)),
            credit: Set(Some(3.0)),
            grade_id: Set(None),
            course_id: Set(class.course_id),
            activity_id: Set(semester.id),
            teach_id: Set(Some(class.id)),
            is_lock: Set(Some(false)),
            created_at: Set(Some(now)),
            updated_at: Set(Some(now)),
            deleted_at: Set(None),
            sync_at: Set(None),
            created_by: Set(None),
            updated_by: Set(None),
            feeder_id: Set(None),
            name: Set(Some("grading_http_test".to_owned())),
            feeder_grade_id: Set(None),
            curiculum_detail_sequence: Set(Some(0)),
        }
        .insert(&db)
        .await
        .expect("insert course row");
        made.rows.push(row.id);
    }
    let adviser = counsellors::ActiveModel {
        id: Set(Uuid::now_v7()),
        decree_id: Set(Uuid::nil()),
        student_id: Set(semesters[0].student_id),
        lecturer_id: Set(other_id),
        created_at: Set(Some(now)),
        updated_at: Set(Some(now)),
        deleted_at: Set(None),
        sync_at: Set(None),
        created_by: Set(None),
        updated_by: Set(None),
    }
    .insert(&db)
    .await
    .expect("insert adviser link");
    made.adviser = Some(adviser.id);
    println!("test class created");

    let mut run = Run { failures: vec![] };
    let me = caller(lecturer_user);
    let them = caller(other_user);
    let student = student_user.first().map(|u| caller(u[0]));
    scenarios(&db, &mut run, &me, &them, student.as_ref(), &made, class.id).await;

    // ── Clean up, then report ───────────────────────────────────────────────────────────────────────────────────────
    components::Entity::delete_many().filter(components::Column::DetailActivityId.is_in(made.rows.clone())).exec(&db).await.expect("delete components");
    detail_activities::Entity::delete_many().filter(detail_activities::Column::Id.is_in(made.rows.clone())).exec(&db).await.expect("delete rows");
    detail_activities::Entity::delete_many().filter(detail_activities::Column::ActivityId.is_in(made.semesters.clone())).exec(&db).await.expect("delete rows");
    student_activities::Entity::delete_many().filter(student_activities::Column::Id.is_in(made.semesters.clone())).exec(&db).await.expect("delete semesters");
    teach_evaluations::Entity::delete_many().filter(teach_evaluations::Column::TeachId.eq(class.id)).exec(&db).await.expect("delete components");
    counsellors::Entity::delete_by_id(adviser.id).exec(&db).await.expect("delete adviser link");
    teach_lecturers::Entity::delete_by_id(assignment.id).exec(&db).await.expect("delete assignment");
    teaches::Entity::delete_by_id(class.id).exec(&db).await.expect("delete class");
    let left = teaches::Entity::find_by_id(class.id).count(&db).await.expect("count")
        + teach_evaluations::Entity::find().filter(teach_evaluations::Column::TeachId.eq(class.id)).count(&db).await.expect("count")
        + detail_activities::Entity::find().filter(detail_activities::Column::Id.is_in(made.rows.clone())).count(&db).await.expect("count")
        + student_activities::Entity::find().filter(student_activities::Column::Id.is_in(made.semesters.clone())).count(&db).await.expect("count")
        + components::Entity::find().filter(components::Column::DetailActivityId.is_in(made.rows.clone())).count(&db).await.expect("count");
    run.check("cleanup", left == 0, || format!("{left} records left"));

    assert!(run.failures.is_empty(), "failed checks:\n{}", run.failures.join("\n"));
}

async fn scenarios(db: &DatabaseConnection, run: &mut Run, me: &Caller<'_>, them: &Caller<'_>, student: Option<&Caller<'_>>, made: &Made, class: Uuid) {
    let sheet_path = format!("academic/campaign/transaction/teaches/{class}/grade-sheet");
    let (row1, row2) = (made.rows[0], made.rows[1]);

    // 1. The empty sheet
    println!("sheet");
    let reply = me.get(&sheet_path).await;
    let sheet = reply.sheet();
    run.check("the lecturer reads the sheet", reply.status == 200 && sheet.is_some(), || reply.brief());
    let Some(sheet) = sheet else { return };
    run.check("both students are on it, without components", sheet.rows.len() == 2 && sheet.evaluations.is_empty(), || {
        format!("{} rows, {} components", sheet.rows.len(), sheet.evaluations.len())
    });
    let reply = me.put(&sheet_path, json!({ "rows": [{ "detail_activity_id": row1, "marks": [] }] })).await;
    run.check("marks need components first", reply.status == 409, || reply.brief());

    // 2. Default components
    let reply = me.post(&format!("{sheet_path}/components"), json!({})).await;
    let Some(sheet) = reply.sheet().filter(|_| reply.status == 200) else {
        run.check("components are created", false, || reply.brief());
        return;
    };
    run.check("components are created", !sheet.evaluations.is_empty(), || "none".into());
    let again = me.post(&format!("{sheet_path}/components"), json!({})).await.sheet().map(|s| s.evaluations.len());
    run.check("creating them twice adds nothing", again == Some(sheet.evaluations.len()), || format!("{again:?}"));
    let evaluations = sheet.evaluations.clone();

    // 3. Saving marks
    println!("marks");
    let all = |mark: f64| evaluations.iter().map(|e| json!({ "evaluation_id": e.id, "mark": mark })).collect::<Vec<_>>();
    let forged = Uuid::new_v4();
    let reply = me
        .put(
            &sheet_path,
            json!({ "rows": [
                { "detail_activity_id": row1, "marks": all(80.0) },
                { "detail_activity_id": row2, "marks": [{ "evaluation_id": evaluations[0].id, "mark": 150.0 }] },
                { "detail_activity_id": forged, "marks": all(100.0) },
            ]}),
        )
        .await;
    let saved: Option<SaveGradeSheetResponse> = serde_json::from_str(&reply.body).ok();
    run.check("marks are saved", reply.status == 200 && saved.is_some(), || reply.brief());
    if let Some(saved) = saved {
        run.check("a row of another class is refused", saved.failed == vec![forged] && saved.saved.len() == 2, || {
            format!("saved {}, failed {}", saved.saved.len(), saved.failed.len())
        });
        let first = saved.sheet.rows.iter().find(|r| r.detail_activity_id == row1).expect("row1");
        let second = saved.sheet.rows.iter().find(|r| r.detail_activity_id == row2).expect("row2");
        let expected = |marks: &[(Uuid, f64)]| final_mark(&marks.iter().copied().collect(), &evaluations);
        let first_expected = expected(&evaluations.iter().map(|e| (e.id, 80.0)).collect::<Vec<_>>());
        let second_expected = expected(&[(evaluations[0].id, 100.0)]);
        run.check("the final mark follows from the components", first.mark == first_expected && second.mark == second_expected, || {
            format!("{} vs {first_expected}, {} vs {second_expected}", first.mark, second.mark)
        });
        let grade = grade_for_mark(first.mark, &saved.sheet.scale).map(|g| g.id);
        run.check("the grade follows from the final mark", first.grade_id == grade, || format!("{:?} vs {grade:?}", first.grade_id));
        let stored = detail_activities::Entity::find_by_id(row1).one(db).await.expect("row").expect("exists");
        run.check("the row stores the final mark and grade", stored.mark == Some(first_expected) && stored.grade_id == grade, || {
            format!("{:?}", stored.mark)
        });
        let count = components::Entity::find().filter(components::Column::DetailActivityId.is_in([row1, row2])).count(db).await.expect("count");
        run.check("one component mark per row and component", count == 2 * evaluations.len() as u64, || format!("{count}"));
    }

    // 4. The lecturer through the general endpoints
    println!("general endpoints, own class");
    let detail = |row: Uuid| format!("academic/student/campaign/detail-activities/{row}");
    let reply = me.put(&detail(row1), json!({ "credit": 6.0 })).await;
    run.check("a lecturer cannot change a row's credit", reply.status == 403, || reply.brief());
    let reply = me.put(&detail(row1), json!({ "is_lock": false })).await;
    run.check("a lecturer cannot reopen a grade", reply.status == 403, || reply.brief());

    // 5. Another lecturer, even one advising a student of the class
    println!("another lecturer");
    let reply = them.get(&sheet_path).await;
    run.check("another lecturer cannot read the sheet", reply.status == 404, || reply.brief());
    let reply = them.put(&sheet_path, json!({ "rows": [{ "detail_activity_id": row1, "marks": all(10.0) }] })).await;
    run.check("another lecturer cannot save marks", reply.status == 404, || reply.brief());
    let reply = them.post(&format!("{sheet_path}/lock"), json!({})).await;
    run.check("another lecturer cannot finalise", reply.status == 404, || reply.brief());
    let reply = them.post("academic/campaign/transaction/teach-evaluations", json!({ "teach_id": class, "name": "x", "evaluation_weight": 5.0 })).await;
    run.check("another lecturer cannot add a component", reply.status == 404, || reply.brief());
    let reply = them.put(&format!("academic/campaign/transaction/teach-evaluations/{}", evaluations[0].id), json!({ "evaluation_weight": 99.0 })).await;
    run.check("another lecturer cannot change a component", reply.status == 404, || reply.brief());
    let reply = them.put(&detail(row1), json!({ "mark": 1.0 })).await;
    run.check("an adviser cannot grade an advisee's course they do not teach", reply.status == 403, || reply.brief());
    let reply = them
        .post(
            "academic/student/campaign/detail-activity-evaluation-components",
            json!({ "detail_activity_id": row1, "course_evaluation_planning_id": evaluations[0].id, "mark": 1.0 }),
        )
        .await;
    run.check("an adviser cannot add a component mark there", reply.status == 403, || reply.brief());
    let mark = detail_activities::Entity::find_by_id(row1).one(db).await.expect("row").and_then(|r| r.mark);
    run.check("the mark is unchanged", mark.is_some_and(|m| m > 1.0), || format!("{mark:?}"));

    match student {
        Some(student) => {
            let reply = student.get(&sheet_path).await;
            run.check("a student cannot read a grade sheet", reply.status == 403, || reply.brief());
        }
        None => run.skip("student", "no active student user"),
    }

    // 6. Finalising
    println!("finalise");
    let total: f64 = evaluations.iter().map(|e| e.weight).sum();
    if total.round() != 100.0 {
        let reply = me.post(&format!("{sheet_path}/lock"), json!({})).await;
        run.check("weights that do not add up to 100 cannot be finalised", reply.status == 409, || reply.brief());
        run.skip("finalised grades", "the course plans weights that do not add up to 100");
        return;
    }
    let reply = me.post(&format!("{sheet_path}/lock"), json!({})).await;
    let locked = reply.sheet().is_some_and(|s| s.rows.iter().all(|r| r.is_lock));
    run.check("the lecturer finalises the grades", reply.status == 200 && locked, || reply.brief());
    let reply = me.put(&sheet_path, json!({ "rows": [{ "detail_activity_id": row1, "marks": all(10.0) }] })).await;
    let refused = serde_json::from_str::<SaveGradeSheetResponse>(&reply.body).is_ok_and(|r| r.saved.is_empty() && r.failed == vec![row1]);
    run.check("a final grade is not saved again", refused, || reply.brief());
    let reply = me.put(&detail(row1), json!({ "mark": 10.0 })).await;
    run.check("a final grade cannot change through the row", reply.status == 409, || reply.brief());
    let reply = me.put(&format!("academic/campaign/transaction/teach-evaluations/{}", evaluations[0].id), json!({ "evaluation_weight": 5.0 })).await;
    run.check("components cannot change once grades are final", reply.status == 409, || reply.brief());
    let mark = detail_activities::Entity::find_by_id(row1).one(db).await.expect("row").and_then(|r| r.mark);
    run.check("the final mark stays", mark.is_some_and(|m| m > 10.0), || format!("{mark:?}"));
}
