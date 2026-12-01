//! Student records: the signed-in person's identities, and an institution's students.

use crate::config::fallback_institution_id;
use crate::controllers::AppController;
use crate::controllers::academic::student::campaign::student_activities::semesters_of;
use crate::controllers::list::{Cursor, ListError};
use crate::dtos::academic::student::{SemesterActivity, Student, pick_student};
use crate::dtos::common::Page;
use crate::models::auth::Session;
use crate::services::api::{ApiClient, ApiError};
use crate::services::institution;
use gpui::{AppContext, Context, Entity, Task};
use std::sync::OnceLock;

const PAGE_SIZE: &str = "20";
const STUDENTS: &str = "academic/student/master/students";

/// A person's own identities, whatever the server's filter returns.
fn own(students: &mut Vec<Student>, individual_id: &str) {
    students.retain(|s| s.individual_id.as_deref().is_none_or(|id| id == individual_id));
}

/// The identity to show: the one behind the active role (`preferred_id`), otherwise the first.
pub fn identity(api: &ApiClient, individual_id: &str, preferred_id: Option<&str>) -> Result<Option<Student>, ApiError> {
    let mut students: Page<Student> = api.get(STUDENTS, &[("individual_id", individual_id), ("page_size", "50")])?;
    own(&mut students.data, individual_id);
    Ok(pick_student(&students.data, preferred_id).cloned())
}

/// The person's admitted student records.
pub fn admitted(individual_id: Option<String>) -> impl Fn(&ApiClient, &Cursor) -> Result<Page<Student>, ListError> + Send + Sync {
    move |api, cursor| {
        let Some(individual_id) = individual_id.as_deref() else { return Ok(Page::single(Vec::new())) };
        let page = cursor.page.to_string();
        let mut query = vec![("individual_id", individual_id), ("page", page.as_str()), ("page_size", PAGE_SIZE)];
        if !cursor.search.is_empty() {
            query.push(("search", cursor.search.as_str()));
        }
        let mut result: Page<Student> = api.get(STUDENTS, &query)?;
        own(&mut result.data, individual_id);
        Ok(result)
    }
}

/// All students of the institution behind the role whose staff record is `staff_id`.
/// The list is never requested without an institution.
pub fn institution_students(staff_id: Option<String>) -> impl Fn(&ApiClient, &Cursor) -> Result<Page<Student>, ListError> + Send + Sync {
    let resolved: OnceLock<String> = OnceLock::new();
    move |api, cursor| {
        let institution_id = match resolved.get() {
            Some(id) => id.clone(),
            None => {
                let found = institution::resolve(api, staff_id.as_deref(), fallback_institution_id().as_deref())?;
                let id = found.ok_or(ListError::NoInstitution)?;
                resolved.get_or_init(|| id).clone()
            }
        };
        let page = cursor.page.to_string();
        let mut query = vec![
            ("institution_id", institution_id.as_str()),
            ("page", page.as_str()),
            ("page_size", PAGE_SIZE),
            ("sort_by", "code"),
            ("sort_dir", "asc"),
        ];
        if !cursor.search.is_empty() {
            query.push(("search", cursor.search.as_str()));
        }
        Ok(api.get("academic/student/master/students", &query)?)
    }
}

#[derive(Debug, Clone, Default)]
pub struct StudentState {
    pub loading: bool,
    pub error: Option<ApiError>,
    /// `None` when the signed-in person is not a student
    pub student: Option<Student>,
    pub activities: Vec<SemesterActivity>,
}

/// Loads the signed-in person's student identity and its semesters. Read-only.
pub struct StudentController {
    pub state: StudentState,
    app: Entity<AppController>,
    task: Option<Task<()>>,
}

impl StudentController {
    pub fn new(app: Entity<AppController>) -> Self {
        Self { state: StudentState::default(), app, task: None }
    }

    pub fn load(&mut self, cx: &mut Context<Self>) {
        if self.state.loading {
            return;
        }
        let Some(session) = self.app.read(cx).session.clone() else { return };
        let Some(individual_id) = session.user.individual_id.clone() else { return };
        self.state = StudentState { loading: true, ..Default::default() };
        cx.notify();

        let app = self.app.clone();
        self.task = Some(cx.spawn(async move |this, cx| {
            let result = cx.background_spawn(async move { fetch(&session, &individual_id) }).await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(state) => this.state = state,
                    // The token is no longer accepted, so only signing in again can help
                    Err(error) if error.is_unauthorized() => app.update(cx, |app, cx| app.sign_out(cx)),
                    Err(error) => this.state = StudentState { error: Some(error), ..Default::default() },
                }
                cx.notify();
            })
            .ok();
        }));
    }
}

/// Blocking: runs on the background executor.
fn fetch(session: &Session, individual_id: &str) -> Result<StudentState, ApiError> {
    let api = ApiClient::new().with_token(session.token.clone());
    let preferred = session.active_role().and_then(|r| r.roleable_id.as_deref());
    let Some(student) = identity(&api, individual_id, preferred)? else {
        return Ok(StudentState::default());
    };
    let activities = semesters_of(&api, &student.id)?;
    Ok(StudentState { student: Some(student), activities, ..Default::default() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::stub::serve;

    fn page(items: &str) -> &'static str {
        Box::leak(format!(r#"{{"data":[{items}],"total":1,"page":1,"page_size":20,"total_pages":1}}"#).into_boxed_str())
    }

    #[test]
    fn admitted_students_are_searched_and_limited_to_the_person() {
        let (base, server) = serve(&[("200 OK", page(r#"{"id":"s1","individual_id":"i1"},{"id":"s9","individual_id":"i9"}"#))]);
        let cursor = Cursor::default().searching("ani");
        let result = admitted(Some("i1".into()))(&ApiClient::with_base(base), &cursor).unwrap();
        assert!(server.join().unwrap()[0].contains("individual_id=i1&page=1&page_size=20&search=ani"));
        assert_eq!(result.data.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(), ["s1"]);
    }
}
