//! Who may read a person (`GET person/master/individual/{id}`) and a lecturer record
//! (`GET academic/lecturer/master/lecturers/{id}` and its charts), through the real router with its RBAC guard.
//!
//! Tokens are made with the application's own JWT secret for users whose active role is the one wanted, so no password
//! is used and nothing is written. A scenario with no suitable user in the database says so and is skipped. Every check
//! is collected and the test fails at the end if any failed. Names and personal data are never printed.
//! Run it with `cargo test --test person_scope_http_test -- --ignored --nocapture`.

use salvo::prelude::*;
use salvo::test::{ResponseExt, TestClient};
use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, Statement};
use uuid::Uuid;
use xsia_xarx::config::jwt::{JwtConfig, create_token};
use xsia_xarx::controllers;
use xsia_xarx::db::connect_db;
use xsia_xarx::middleware::rbac::{INSTITUTION_ADMIN_POSITION_TYPE_IDS, UNIT_SCOPED_POSITION_TYPE_IDS};

const API: &str = "http://127.0.0.1:5800/api/v1";
const STUDENT: &str = "App\\Models\\Academic\\Student\\Master\\Student";
const LECTURER: &str = "App\\Models\\Academic\\Lecturer\\Master\\Lecturer";
const STAFF: &str = "App\\Models\\Institution\\Master\\Staff";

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

/// The uuid columns `columns` of the first row `sql` returns
async fn first(db: &DatabaseConnection, sql: &str, columns: &[&str]) -> Option<Vec<Uuid>> {
    let row = db.query_one_raw(Statement::from_string(DbBackend::Postgres, sql.to_owned())).await.expect("query")?;
    columns.iter().map(|c| row.try_get::<Uuid>("", c).ok()).collect()
}

fn in_list(ids: &[Uuid]) -> String {
    ids.iter().map(|id| format!("'{id}'")).collect::<Vec<_>>().join(",")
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

struct Caller<'a> {
    service: &'a Service,
    token: Option<String>,
}

impl Caller<'_> {
    async fn status(&self, path: &str) -> u16 {
        let mut request = TestClient::get(format!("{API}/{path}"));
        if let Some(token) = &self.token {
            request = request.add_header("authorization", format!("Bearer {token}"), true);
        }
        let mut res = request.send(self.service).await;
        let _ = res.take_string().await;
        res.status_code.map_or(0, |s| s.as_u16())
    }

    /// The rows of a list endpoint, if it answered 200
    async fn rows(&self, path: &str) -> Option<Vec<serde_json::Value>> {
        let mut request = TestClient::get(format!("{API}/{path}"));
        if let Some(token) = &self.token {
            request = request.add_header("authorization", format!("Bearer {token}"), true);
        }
        let mut res = request.send(self.service).await;
        let body = res.take_string().await.ok()?;
        if res.status_code.map_or(0, |s| s.as_u16()) != 200 {
            return None;
        }
        serde_json::from_str::<serde_json::Value>(&body).ok()?.get("data")?.as_array().cloned()
    }

    async fn person(&self, id: Uuid) -> u16 {
        self.status(&format!("person/master/individual/{id}")).await
    }

    async fn lecturer(&self, id: Uuid) -> u16 {
        self.status(&format!("academic/lecturer/master/lecturers/{id}")).await
    }
}

/// Checks a status and names the scenario
async fn expect(run: &mut Run, scenario: &str, status: u16, wanted: u16) {
    run.check(scenario, status == wanted, || format!("status {status}, wanted {wanted}"));
}

#[tokio::test]
#[ignore]
async fn people_are_read_only_within_the_callers_scope() {
    let db = connect_db().await.expect("Failed to connect to the database");
    let config = JwtConfig::from_env();
    let mut api = Router::with_path("api/v1").hoop(InjectDb(db.clone()));
    api = api.append(&mut controllers::api_routers());
    let service = Service::new(Router::new().push(api));
    let caller = |user: Uuid| Caller { service: &service, token: Some(create_token(user, &config).expect("token")) };
    let mut run = Run { failures: vec![] };

    // ── No token ────────────────────────────────────────────────────────────────────────────────────────────────────
    println!("no token");
    let anonymous = Caller { service: &service, token: None };
    let any_person = first(&db, "SELECT id AS c0 FROM person_master.individuals WHERE deleted_at IS NULL LIMIT 1", &["c0"]).await;
    if let Some(ids) = &any_person {
        expect(&mut run, "a person without a token", anonymous.person(ids[0]).await, 401).await;
    }

    // ── Lecturer ────────────────────────────────────────────────────────────────────────────────────────────────────
    println!("lecturer");
    let lecturer = first(
        &db,
        &format!(
            "SELECT u.id AS c0, u.individual_id AS c1, l.id AS c2 FROM auth.roles r JOIN auth.users u ON u.id = r.user_id \
             JOIN academic_lecturer_master.lecturers l ON l.id = r.roleable_id AND l.deleted_at IS NULL \
             WHERE r.roleable_type = '{LECTURER}' AND {ACTIVE_ROLE} AND u.individual_id = l.individual_id \
               AND EXISTS (SELECT 1 FROM academic_student_adviser.counsellors c JOIN academic_student_master.students s ON s.id = c.student_id \
                           WHERE c.lecturer_id = l.id AND c.deleted_at IS NULL AND s.deleted_at IS NULL) LIMIT 1"
        ),
        &["c0", "c1", "c2"],
    )
    .await;
    match lecturer {
        Some(ids) => {
            let (user, own_person, own_lecturer) = (ids[0], ids[1], ids[2]);
            let me = caller(user);
            expect(&mut run, "a lecturer reads their own person", me.person(own_person).await, 200).await;
            expect(&mut run, "a lecturer reads their own lecturer record", me.lecturer(own_lecturer).await, 200).await;
            for chart in ["yearly-credit-trends", "teach-lecture-chart"] {
                let status = me.status(&format!("academic/lecturer/master/lecturers/{own_lecturer}/{chart}")).await;
                run.check(&format!("a lecturer reads their own {chart}"), status != 404 && status < 500, || format!("status {status}"));
            }
            let advisee = first(
                &db,
                &format!(
                    "SELECT s.individual_id AS c0 FROM academic_student_adviser.counsellors c JOIN academic_student_master.students s ON s.id = c.student_id \
                     WHERE c.lecturer_id = '{own_lecturer}' AND c.deleted_at IS NULL AND s.deleted_at IS NULL LIMIT 1"
                ),
                &["c0"],
            )
            .await
            .expect("filtered");
            expect(&mut run, "a lecturer reads an advisee's person", me.person(advisee[0]).await, 200).await;

            let stranger = first(
                &db,
                &format!(
                    "SELECT s.individual_id AS c0 FROM academic_student_master.students s WHERE s.deleted_at IS NULL \
                       AND s.individual_id <> '{own_person}' \
                       AND s.id NOT IN (SELECT student_id FROM academic_student_adviser.counsellors WHERE lecturer_id = '{own_lecturer}') \
                       AND s.id NOT IN (SELECT sa.student_id FROM academic_student_campaign.student_activities sa \
                           JOIN academic_student_campaign.detail_activities d ON d.activity_id = sa.id \
                           JOIN academic_campaign_transaction.teach_lecturers tl ON tl.teach_id = d.teach_id AND tl.deleted_at IS NULL \
                           WHERE tl.lecturer_id = '{own_lecturer}') \
                       AND s.id NOT IN (SELECT sa.student_id FROM academic_student_campaign.student_activities sa \
                           JOIN academic_student_campaign.detail_activities d ON d.activity_id = sa.id \
                           JOIN academic_student_final_assignment_transaction.advisers a ON a.detail_activity_id = d.id \
                           WHERE a.lecturer_id = '{own_lecturer}') \
                       AND s.individual_id NOT IN (SELECT individual_id FROM academic_lecturer_master.lecturers) LIMIT 1"
                ),
                &["c0"],
            )
            .await;
            match stranger {
                Some(ids) => expect(&mut run, "a lecturer cannot read an unrelated student's person", me.person(ids[0]).await, 404).await,
                None => run.skip("unrelated student", "every student is related to this lecturer"),
            }
            let colleague = first(
                &db,
                &format!("SELECT id AS c0, individual_id AS c1 FROM academic_lecturer_master.lecturers WHERE deleted_at IS NULL AND id <> '{own_lecturer}' AND individual_id <> '{own_person}' LIMIT 1"),
                &["c0", "c1"],
            )
            .await;
            match colleague {
                Some(ids) => {
                    expect(&mut run, "a lecturer cannot read another lecturer record", me.lecturer(ids[0]).await, 404).await;
                    expect(&mut run, "a lecturer cannot read another lecturer's person", me.person(ids[1]).await, 404).await;
                    let status = me.status(&format!("academic/lecturer/master/lecturers/{}/teach-lecture-chart", ids[0])).await;
                    run.check("a lecturer cannot read another lecturer's chart", status == 404 || status == 403, || format!("status {status}"));

                    // the list keeps every name but only the caller's own personal fields
                    match me.rows("academic/lecturer/master/lecturers?page_size=1000").await {
                        Some(rows) => {
                            let nil = Uuid::nil().to_string();
                            let row = |id: Uuid| rows.iter().find(|r| r["id"] == id.to_string());
                            run.check("the lecturer list still names another lecturer", row(ids[0]).is_some_and(|r| r["code"].is_string()), || "missing".into());
                            run.check(
                                "the lecturer list hides another lecturer's person and employment fields",
                                row(ids[0]).is_some_and(|r| r["individual_id"] == nil.as_str() && r["nuptk"].is_null() && r["identification_number"].is_null()),
                                || "personal fields present".into(),
                            );
                            run.check(
                                "the lecturer list keeps a lecturer's own person",
                                row(own_lecturer).is_some_and(|r| r["individual_id"] == own_person.to_string()),
                                || "own person missing".into(),
                            );
                        }
                        None => run.skip("lecturer list", "this role cannot list lecturers"),
                    }
                    if let Some(rows) = me.rows(&format!("academic/lecturer/master/lecturers?individual_id={}", ids[1])).await {
                        run.check("another lecturer's records cannot be listed by their person", rows.is_empty(), || format!("{} rows", rows.len()));
                    }
                }
                None => run.skip("another lecturer", "no second lecturer"),
            }
        }
        None => run.skip("lecturer", "no active lecturer user with advisees"),
    }

    // ── Student ─────────────────────────────────────────────────────────────────────────────────────────────────────
    println!("student");
    let student = first(
        &db,
        &format!(
            "SELECT u.id AS c0, s.individual_id AS c1, s.id AS c2 FROM auth.roles r JOIN auth.users u ON u.id = r.user_id \
             JOIN academic_student_master.students s ON s.id = r.roleable_id AND s.deleted_at IS NULL \
             WHERE r.roleable_type = '{STUDENT}' AND {ACTIVE_ROLE} AND u.individual_id = s.individual_id LIMIT 1"
        ),
        &["c0", "c1", "c2"],
    )
    .await;
    match student {
        Some(ids) => {
            let me = caller(ids[0]);
            expect(&mut run, "a student reads their own person", me.person(ids[1]).await, 200).await;
            let other = first(
                &db,
                &format!("SELECT individual_id AS c0 FROM academic_student_master.students WHERE deleted_at IS NULL AND individual_id <> '{}' LIMIT 1", ids[1]),
                &["c0"],
            )
            .await;
            if let Some(other) = other {
                expect(&mut run, "a student cannot read another student's person", me.person(other[0]).await, 404).await;
            }
            let any_lecturer = first(&db, "SELECT id AS c0, individual_id AS c1 FROM academic_lecturer_master.lecturers WHERE deleted_at IS NULL LIMIT 1", &["c0", "c1"]).await;
            if let Some(l) = any_lecturer {
                expect(&mut run, "a student cannot read a lecturer record", me.lecturer(l[0]).await, 404).await;
                expect(&mut run, "a student cannot read a lecturer's person", me.person(l[1]).await, 404).await;
            }
        }
        None => run.skip("student", "no active student user"),
    }

    // ── Study program head ──────────────────────────────────────────────────────────────────────────────────────────
    println!("study program head");
    let head = first(
        &db,
        &format!(
            "SELECT u.id AS c0, st.unit_id AS c1 FROM auth.roles r JOIN auth.users u ON u.id = r.user_id \
             JOIN institution_master.staffes st ON st.id = r.roleable_id AND st.deleted_at IS NULL \
             JOIN institution_master.units un ON un.id = st.unit_id JOIN institution_reference.unit_types ut ON ut.id = un.unit_type_id AND ut.code = 5 \
             WHERE r.roleable_type = '{STAFF}' AND r.position_type_id IN ({}) AND {ACTIVE_ROLE} \
               AND (st.end_date IS NULL OR st.end_date >= current_date) LIMIT 1",
            in_list(UNIT_SCOPED_POSITION_TYPE_IDS)
        ),
        &["c0", "c1"],
    )
    .await;
    match head {
        Some(ids) => {
            let (me, unit) = (caller(ids[0]), ids[1]);
            let pick = |sql: String| {
                let db = db.clone();
                async move { first(&db, &sql, &["c0"]).await.map(|r| r[0]) }
            };
            let inside = pick(format!("SELECT individual_id AS c0 FROM academic_student_master.students WHERE deleted_at IS NULL AND unit_id = '{unit}' LIMIT 1")).await;
            let outside = pick(format!(
                "SELECT s.individual_id AS c0 FROM academic_student_master.students s WHERE s.deleted_at IS NULL AND s.unit_id <> '{unit}' \
                   AND s.individual_id NOT IN (SELECT individual_id FROM academic_student_master.students WHERE unit_id = '{unit}') \
                   AND s.individual_id NOT IN (SELECT individual_id FROM academic_lecturer_master.lecturers) \
                   AND s.individual_id NOT IN (SELECT individual_id FROM institution_master.employees) LIMIT 1"
            ))
            .await;
            let homebased = pick(format!(
                "SELECT h.lecturer_id AS c0 FROM academic_lecturer_transaction.homebases h JOIN academic_lecturer_master.lecturers l ON l.id = h.lecturer_id \
                 WHERE h.unit_id = '{unit}' AND h.deleted_at IS NULL AND l.deleted_at IS NULL LIMIT 1"
            ))
            .await;
            let elsewhere = pick(format!(
                "SELECT l.id AS c0 FROM academic_lecturer_master.lecturers l WHERE l.deleted_at IS NULL \
                   AND l.id NOT IN (SELECT lecturer_id FROM academic_lecturer_transaction.homebases WHERE unit_id = '{unit}' AND deleted_at IS NULL) \
                   AND l.individual_id NOT IN (SELECT u.individual_id FROM auth.users u WHERE u.id = '{}') LIMIT 1",
                ids[0]
            ))
            .await;
            match inside {
                Some(id) => expect(&mut run, "a program head reads a student of their unit", me.person(id).await, 200).await,
                None => run.skip("student of the unit", "none"),
            }
            match outside {
                Some(id) => expect(&mut run, "a program head cannot read a student of another unit", me.person(id).await, 404).await,
                None => run.skip("student of another unit", "none"),
            }
            match homebased {
                Some(id) => expect(&mut run, "a program head reads a lecturer homebased in their unit", me.lecturer(id).await, 200).await,
                None => run.skip("lecturer of the unit", "none"),
            }
            match elsewhere {
                Some(id) => expect(&mut run, "a program head cannot read a lecturer homebased elsewhere", me.lecturer(id).await, 404).await,
                None => run.skip("lecturer elsewhere", "none"),
            }
        }
        None => run.skip("program head", "no active study program head user"),
    }

    // ── Institution manager ─────────────────────────────────────────────────────────────────────────────────────────
    println!("institution manager");
    let manager = first(
        &db,
        &format!(
            "SELECT u.id AS c0 FROM auth.roles r JOIN auth.users u ON u.id = r.user_id \
             WHERE r.position_type_id IN ({}) AND {ACTIVE_ROLE} LIMIT 1",
            in_list(INSTITUTION_ADMIN_POSITION_TYPE_IDS)
        ),
        &["c0"],
    )
    .await;
    match (manager, any_person) {
        (Some(ids), Some(person)) => {
            let me = caller(ids[0]);
            let unattached = first(
                &db,
                "SELECT id AS c0 FROM person_master.individuals i WHERE deleted_at IS NULL \
                   AND id NOT IN (SELECT individual_id FROM academic_student_master.students) \
                   AND id NOT IN (SELECT individual_id FROM academic_lecturer_master.lecturers) \
                   AND id NOT IN (SELECT individual_id FROM institution_master.employees) LIMIT 1",
                &["c0"],
            )
            .await;
            expect(&mut run, "an institution manager reads a person", me.person(person[0]).await, 200).await;
            match unattached {
                Some(id) => expect(&mut run, "an institution manager reads a person attached to nothing yet", me.person(id[0]).await, 200).await,
                None => run.skip("unattached person", "none"),
            }
        }
        _ => run.skip("institution manager", "no active institution manager user"),
    }

    assert!(run.failures.is_empty(), "failed checks:\n{}", run.failures.join("\n"));
}
