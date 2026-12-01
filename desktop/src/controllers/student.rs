use crate::controllers::AppController;
use crate::models::Session;
use crate::controllers::student_data;
use crate::models::academic::student::{SemesterActivity, Student, newest_first};
use crate::models::common::Page;
use crate::services::api::{ApiClient, ApiError};
use gpui::{AppContext, Context, Entity, Task};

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
    let Some(student) = student_data::identity(&api, individual_id, preferred)? else {
        return Ok(StudentState::default());
    };
    let mut activities: Page<SemesterActivity> =
        api.get("academic/student/campaign/student-activities", &[("student_id", student.id.as_str()), ("page_size", "50")])?;
    newest_first(&mut activities.data);
    Ok(StudentState { student: Some(student), activities: activities.data, ..Default::default() })
}
