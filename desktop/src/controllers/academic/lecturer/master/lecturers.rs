//! The signed-in lecturer's own profile: their person record and their lecturer record. Read-only.
//! Follows `loadLecturerProfile` in `web_app/src/server/lecturer.ts`.

use crate::controllers::AppController;
use crate::dtos::academic::lecturer::{AssignedTeach, Lecturer};
use crate::dtos::person::Individual;
use crate::models::auth::{RoleKey, Session};
use crate::services::api::{ApiClient, ApiError};
use gpui::{AppContext, Context, Entity, Task};

const NIL: &str = "00000000-0000-0000-0000-000000000000";

#[derive(Debug, Clone, Default)]
pub struct LecturerProfileState {
    pub loading: bool,
    pub error: Option<ApiError>,
    pub individual: Option<Individual>,
    /// `None` when no lecturer record is linked to the account
    pub lecturer: Option<Lecturer>,
}

/// The lecturer record to show: the person's own, otherwise the one behind an active lecturer role.
fn lecturer_id(individual: Option<&Individual>, session: &Session) -> Option<String> {
    let own = individual.and_then(|i| i.lecturer.as_ref()).map(|l| l.id.clone());
    let from_role = (session.role_key() == RoleKey::Lecturer)
        .then(|| session.active_role().and_then(|r| r.roleable_id.clone()))
        .flatten();
    own.or(from_role).filter(|id| !id.is_empty() && id != NIL)
}

/// The lecturer's classes, from the dedicated endpoint: the record's `show` does not always carry them.
/// Only a rejected token is an error; otherwise the profile shows without classes.
fn assigned_teaches(api: &ApiClient, lecturer_id: &str) -> Result<Vec<AssignedTeach>, ApiError> {
    match api.get(&format!("academic/campaign/transaction/teaches/lecturer/{lecturer_id}"), &[]) {
        Ok(teaches) => Ok(teaches),
        Err(error) if error.is_unauthorized() => Err(error),
        Err(_) => Ok(Vec::new()),
    }
}

/// Blocking: runs on the background executor.
fn fetch(session: &Session) -> Result<LecturerProfileState, ApiError> {
    fetch_with(&ApiClient::new().with_token(session.token.clone()), session)
}

fn fetch_with(api: &ApiClient, session: &Session) -> Result<LecturerProfileState, ApiError> {
    let individual: Option<Individual> = match session.user.individual_id.as_deref() {
        Some(id) => Some(api.get(&format!("person/master/individual/{id}"), &[])?),
        None => None,
    };
    let lecturer = match lecturer_id(individual.as_ref(), session) {
        Some(id) => match api.get::<Lecturer>(&format!("academic/lecturer/master/lecturers/{id}"), &[]) {
            Ok(mut lecturer) => {
                if lecturer.assigned_teaches.is_empty() {
                    lecturer.assigned_teaches = assigned_teaches(api, &lecturer.id)?;
                }
                Some(lecturer.shaped())
            }
            Err(error) if error.status == Some(404) => None,
            Err(error) => return Err(error),
        },
        None => None,
    };
    Ok(LecturerProfileState { individual, lecturer, ..Default::default() })
}

pub struct LecturerProfileController {
    pub state: LecturerProfileState,
    app: Entity<AppController>,
    task: Option<Task<()>>,
}

impl LecturerProfileController {
    pub fn new(app: Entity<AppController>) -> Self {
        Self { state: LecturerProfileState::default(), app, task: None }
    }

    pub fn load(&mut self, cx: &mut Context<Self>) {
        if self.state.loading {
            return;
        }
        let Some(session) = self.app.read(cx).session.clone() else { return };
        self.state = LecturerProfileState { loading: true, ..Default::default() };
        cx.notify();

        let app = self.app.clone();
        self.task = Some(cx.spawn(async move |this, cx| {
            let result = cx.background_spawn(async move { fetch(&session) }).await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(state) => this.state = state,
                    // The token is no longer accepted, so only signing in again can help
                    Err(error) if error.is_unauthorized() => app.update(cx, |app, cx| app.sign_out(cx)),
                    Err(error) => this.state = LecturerProfileState { error: Some(error), ..Default::default() },
                }
                cx.notify();
            })
            .ok();
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dtos::auth::{Role, User};
    use crate::library::stub::serve;

    fn session(individual: Option<&str>, role_name: &str, roleable: Option<&str>) -> Session {
        Session {
            token: "t".into(),
            user: User {
                individual_id: individual.map(str::to_owned),
                current_role_id: Some("r1".into()),
                roles: vec![Role { id: "r1".into(), name: role_name.into(), roleable_id: roleable.map(str::to_owned), ..Default::default() }],
                ..Default::default()
            },
        }
    }

    #[test]
    fn the_person_record_wins_over_the_role() {
        let person: Individual = serde_json::from_str(r#"{"id":"i1","lecturer":{"id":"own"}}"#).unwrap();
        let bare: Individual = serde_json::from_str(r#"{"id":"i1","lecturer":null}"#).unwrap();
        let lecturer = session(Some("i1"), "Dosen", Some("from-role"));
        assert_eq!(lecturer_id(Some(&person), &lecturer).as_deref(), Some("own"));
        assert_eq!(lecturer_id(Some(&bare), &lecturer).as_deref(), Some("from-role"));
        assert_eq!(lecturer_id(None, &lecturer).as_deref(), Some("from-role"));
        assert_eq!(lecturer_id(Some(&bare), &session(Some("i1"), "Dosen", Some(NIL))), None);
        assert_eq!(lecturer_id(Some(&bare), &session(Some("i1"), "Mahasiswa", Some("s1"))), None, "a student role is no lecturer");
    }

    #[test]
    fn reads_the_person_then_the_lecturer() {
        let (base, server) = serve(&[
            ("200 OK", r#"{"id":"i1","name":"Sample","lecturer":{"id":"l1"}}"#),
            ("200 OK", r#"{"id":"l1","code":"0001","homebases":[{"unit_name":"Unit"}]}"#),
            ("200 OK", r#"[{"lecturer_id":"l1","credit":3.0,"academic_year_id":"y1"},{"lecturer_id":"other","credit":2.0}]"#),
        ]);
        let state = fetch_with(&ApiClient::with_base(base), &session(Some("i1"), "Dosen", None)).unwrap();
        let requests = server.join().unwrap();
        assert!(requests[0].starts_with("GET /api/v1/person/master/individual/i1 "), "{}", requests[0]);
        assert!(requests[1].starts_with("GET /api/v1/academic/lecturer/master/lecturers/l1 "), "{}", requests[1]);
        assert!(requests[2].starts_with("GET /api/v1/academic/campaign/transaction/teaches/lecturer/l1 "), "{}", requests[2]);
        let lecturer = state.lecturer.unwrap();
        assert_eq!((lecturer.unit(), lecturer.assigned_teaches.len(), lecturer.total_credits()), (Some("Unit"), 1, 3.0));
    }

    #[test]
    fn a_missing_lecturer_record_is_not_an_error() {
        let (base, server) = serve(&[
            ("200 OK", r#"{"id":"i1","name":"Sample","lecturer":{"id":"gone"}}"#),
            ("404 Not Found", r#"{"message":"Lecturer not found"}"#),
        ]);
        let state = fetch_with(&ApiClient::with_base(base), &session(Some("i1"), "Dosen", None)).unwrap();
        server.join().unwrap();
        assert!(state.individual.is_some() && state.lecturer.is_none());
    }
}
