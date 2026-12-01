//! Courses of a semester: reading them, and taking and dropping classes. The server decides what is
//! allowed; after every attempt, successful or not, both lists are read again so the screen shows
//! what really happened.

use crate::controllers::AppController;
use crate::controllers::list::{Cursor, ListError};
use crate::dtos::academic::student::{CourseRow, Offering, Offerings};
use crate::dtos::common::Page;
use crate::library::i18n::{Lang, Msg};
use crate::services::api::{ApiClient, ApiError};
use gpui::{AppContext, Context, Entity, Task};
use serde_json::{Value, json};

/// The courses of one semester.
pub fn courses(activity_id: String) -> impl Fn(&ApiClient, &Cursor) -> Result<Page<CourseRow>, ListError> + Send + Sync {
    move |api, _| {
        let query = [("activity_id", activity_id.as_str()), ("page_size", "100")];
        let page: Page<CourseRow> = api.get("academic/student/campaign/detail-activities", &query)?;
        Ok(Page::single(page.data.into_iter().filter(|c| c.activity_id == activity_id).collect()))
    }
}

const DETAILS: &str = "academic/student/campaign/detail-activities";

#[derive(Debug, Clone)]
pub enum Change {
    Take { teach_id: String, course_id: String },
    Drop { detail_id: String },
}

impl Change {
    fn failure(&self) -> Msg {
        match self {
            Self::Take { .. } => Msg::EnrollFailed,
            Self::Drop { .. } => Msg::DropFailed,
        }
    }
}

/// Blocking. The request names only the class; the server fills in everything else.
fn apply(api: &ApiClient, activity_id: &str, change: &Change) -> Result<(), ApiError> {
    match change {
        Change::Take { teach_id, course_id } => {
            let body = json!({ "activity_id": activity_id, "teach_id": teach_id, "course_id": course_id });
            api.post_json::<Value>(DETAILS, &body).map(drop)
        }
        Change::Drop { detail_id } => api.delete::<Value>(&format!("{DETAILS}/{detail_id}")).map(drop),
    }
}

/// What the screen shows
#[derive(Debug, Clone, Default)]
pub struct Plan {
    pub offerings: Offerings,
    pub taken: Vec<CourseRow>,
}

/// Blocking: reads the offered classes and the courses already taken.
fn fetch(api: &ApiClient, activity_id: &str) -> Result<Plan, ApiError> {
    let offerings = api.get(&format!("{DETAILS}/offerings/{activity_id}"), &[])?;
    let taken = match courses(activity_id.to_owned())(api, &Cursor::default()) {
        Ok(page) => page.data,
        Err(ListError::Api(error)) => return Err(error),
        Err(ListError::NoInstitution) => Vec::new(),
    };
    Ok(Plan { offerings, taken })
}

/// Dropping needs a second click on the same course. Returns whether this click confirms.
fn confirm(pending: &mut Option<String>, detail_id: &str) -> bool {
    let confirmed = pending.as_deref() == Some(detail_id);
    *pending = (!confirmed).then(|| detail_id.to_owned());
    confirmed
}

#[derive(Debug, Clone, Default)]
pub struct EnrollmentState {
    pub loading: bool,
    /// A change is on its way; no other may start
    pub busy: bool,
    /// `None` until the first successful read
    pub plan: Option<Plan>,
    pub load_error: Option<ApiError>,
    /// The last change that failed, until the next one
    pub failed: Option<(Msg, ApiError)>,
    /// Course row waiting for its second "drop" click
    pub pending_drop: Option<String>,
}

impl EnrollmentState {
    pub fn failure_text(&self, lang: Lang) -> Option<String> {
        self.failed.as_ref().map(|(what, error)| format!("{} {}", what.text(lang), error.text(lang)))
    }
}

pub struct EnrollmentController {
    pub state: EnrollmentState,
    app: Entity<AppController>,
    activity_id: String,
    task: Option<Task<()>>,
}

impl EnrollmentController {
    pub fn new(app: Entity<AppController>, activity_id: String) -> Self {
        Self { state: EnrollmentState::default(), app, activity_id, task: None }
    }

    pub fn load(&mut self, cx: &mut Context<Self>) {
        if !self.state.busy {
            self.state.failed = None;
            self.run(None, cx);
        }
    }

    pub fn take(&mut self, offering: &Offering, cx: &mut Context<Self>) {
        if self.state.busy {
            return;
        }
        self.state.pending_drop = None;
        let change = Change::Take { teach_id: offering.teach_id.clone(), course_id: offering.course_id.clone() };
        self.run(Some(change), cx);
    }

    pub fn drop_course(&mut self, detail_id: &str, cx: &mut Context<Self>) {
        if self.state.busy {
            return;
        }
        if confirm(&mut self.state.pending_drop, detail_id) {
            self.run(Some(Change::Drop { detail_id: detail_id.to_owned() }), cx);
        }
        cx.notify();
    }

    /// Applies `change`, if any, then reads the plan again.
    fn run(&mut self, change: Option<Change>, cx: &mut Context<Self>) {
        let Some(token) = self.app.read(cx).session.as_ref().map(|s| s.token.clone()) else { return };
        if change.is_some() {
            self.state.busy = true;
            self.state.failed = None;
        }
        self.state.loading = true;
        self.state.load_error = None;
        cx.notify();

        let activity_id = self.activity_id.clone();
        let app = self.app.clone();
        self.task = Some(cx.spawn(async move |this, cx| {
            let (failed, plan) = cx
                .background_spawn(async move {
                    let api = ApiClient::new().with_token(token);
                    let failed = change.and_then(|c| apply(&api, &activity_id, &c).err().map(|e| (c.failure(), e)));
                    (failed, fetch(&api, &activity_id))
                })
                .await;
            this.update(cx, |this, cx| {
                this.state.busy = false;
                this.state.loading = false;
                let unauthorized = failed.as_ref().is_some_and(|(_, e)| e.is_unauthorized()) || plan.as_ref().is_err_and(ApiError::is_unauthorized);
                if unauthorized {
                    app.update(cx, |app, cx| app.sign_out(cx));
                    return;
                }
                this.state.failed = failed;
                match plan {
                    Ok(plan) => this.state.plan = Some(plan),
                    // never leave a list on screen that may no longer be true
                    Err(error) => {
                        this.state.plan = None;
                        this.state.load_error = Some(error);
                    }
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
    use crate::library::stub::serve;

    fn page(items: &str) -> &'static str {
        Box::leak(format!(r#"{{"data":[{items}],"total":1,"page":1,"page_size":20,"total_pages":1}}"#).into_boxed_str())
    }

    #[test]
    fn courses_of_another_semester_are_dropped() {
        let (base, server) = serve(&[("200 OK", page(r#"{"activity_id":"a1"},{"activity_id":"other"}"#))]);
        let result = courses("a1".into())(&ApiClient::with_base(base), &Cursor::default()).unwrap();
        assert!(server.join().unwrap()[0].contains("detail-activities?activity_id=a1&page_size=100"));
        assert_eq!((result.data.len(), result.total, result.total_pages), (1, 1, 1));
    }

    #[test]
    fn taking_sends_only_the_class_and_dropping_deletes_the_row() {
        let (base, server) = serve(&[("200 OK", "{}"), ("200 OK", r#"{"message":"ok"}"#)]);
        let api = ApiClient::with_base(base);
        apply(&api, "a1", &Change::Take { teach_id: "t1".into(), course_id: "c1".into() }).unwrap();
        apply(&api, "a1", &Change::Drop { detail_id: "d1".into() }).unwrap();
        let requests = server.join().unwrap();
        assert!(requests[0].starts_with("POST /api/v1/academic/student/campaign/detail-activities "), "{}", requests[0]);
        assert!(requests[1].starts_with("DELETE /api/v1/academic/student/campaign/detail-activities/d1 "), "{}", requests[1]);
        let sent: Value = serde_json::from_str(requests[0].split("\r\n\r\n").nth(1).unwrap()).unwrap();
        assert_eq!(sent, json!({ "activity_id": "a1", "teach_id": "t1", "course_id": "c1" }));
    }

    #[test]
    fn the_plan_is_read_from_both_endpoints() {
        let (base, server) = serve(&[
            ("200 OK", r#"{"locked":true,"max_credits":24.0,"credits_taken":3.0,"offerings":[]}"#),
            ("200 OK", r#"{"data":[{"id":"d1","activity_id":"a1"}],"total":1,"page":1,"page_size":100,"total_pages":1}"#),
        ]);
        let plan = fetch(&ApiClient::with_base(base), "a1").unwrap();
        let requests = server.join().unwrap();
        assert!(requests[0].starts_with("GET /api/v1/academic/student/campaign/detail-activities/offerings/a1 "), "{}", requests[0]);
        assert_eq!((plan.offerings.locked, plan.taken[0].id.as_str()), (true, "d1"));
    }

    #[test]
    fn dropping_needs_two_clicks_on_the_same_course() {
        let mut pending = None;
        assert!(!confirm(&mut pending, "d1"));
        assert!(!confirm(&mut pending, "d2"), "another course starts over");
        assert!(confirm(&mut pending, "d2"));
        assert_eq!(pending, None);
    }
}
