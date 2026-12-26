//! A student's semesters, and the documents printed from them.

use crate::controllers::AppController;
use crate::controllers::academic::student::master::students::identity;
use crate::controllers::list::{Cursor, ListError, resolve_institution};
use crate::dtos::academic::student::{SemesterActivity, newest_first};
use crate::dtos::common::Page;
use crate::library::files;
use crate::library::i18n::{Lang, Msg};
use crate::services::api::{ApiClient, ApiError};
use gpui::{AppContext, Context, Entity, Task};
use std::path::PathBuf;
use std::sync::OnceLock;

const PAGE_SIZE: &str = "20";
const ACTIVITIES: &str = "academic/student/campaign/student-activities";

/// Up to 50 semesters of one student, newest first.
pub fn semesters_of(api: &ApiClient, student_id: &str) -> Result<Vec<SemesterActivity>, ApiError> {
    let mut page: Page<SemesterActivity> = api.get(ACTIVITIES, &[("student_id", student_id), ("page_size", "50")])?;
    newest_first(&mut page.data);
    Ok(page.data)
}

/// Semesters of the signed-in student, in the server's order.
pub fn activities(
    individual_id: Option<String>,
    preferred_id: Option<String>,
) -> impl Fn(&ApiClient, &Cursor) -> Result<Page<SemesterActivity>, ListError> + Send + Sync {
    let resolved: OnceLock<Option<String>> = OnceLock::new();
    move |api, cursor| {
        let student_id = match resolved.get() {
            Some(id) => id.clone(),
            None => {
                let found = match &individual_id {
                    Some(individual_id) => identity(api, individual_id, preferred_id.as_deref())?.map(|s| s.id),
                    None => None,
                };
                resolved.get_or_init(|| found).clone()
            }
        };
        let Some(student_id) = student_id else { return Ok(Page::single(Vec::new())) };
        let page = cursor.page.to_string();
        let query = [("student_id", student_id.as_str()), ("page", page.as_str()), ("page_size", PAGE_SIZE)];
        Ok(api.get("academic/student/campaign/student-activities", &query)?)
    }
}

/// Semester activities (KRS/KHS records) of every student in the institution.
pub fn institution_activities(staff_id: Option<String>) -> impl Fn(&ApiClient, &Cursor) -> Result<Page<SemesterActivity>, ListError> + Send + Sync {
    let resolved: OnceLock<String> = OnceLock::new();
    move |api, cursor| {
        let institution_id = resolve_institution(api, &resolved, staff_id.as_deref())?;
        let page = cursor.page.to_string();
        let mut query = vec![
            ("institution_id", institution_id.as_str()),
            ("page", page.as_str()),
            ("page_size", PAGE_SIZE),
            ("sort_by", "student_code"),
            ("sort_dir", "asc"),
        ];
        if !cursor.search.is_empty() {
            query.push(("search", cursor.search.as_str()));
        }
        Ok(api.get(ACTIVITIES, &query)?)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Document {
    /// KRS, the study plan card
    StudyPlan,
    /// KHS, the study result card
    StudyResult,
}

impl Document {
    fn endpoint(self, activity_id: &str) -> String {
        let name = match self {
            Self::StudyPlan => "print_activity_plan",
            Self::StudyResult => "print_activity_result",
        };
        format!("academic/student/campaign/student-activities/{name}/{activity_id}")
    }

    fn short_name(self) -> &'static str {
        match self {
            Self::StudyPlan => "KRS",
            Self::StudyResult => "KHS",
        }
    }
}

#[derive(Debug, Clone)]
pub enum PrintError {
    Api(ApiError),
    NotPdf,
    Dialog(String),
    Write(String),
}

impl PrintError {
    pub fn text(&self, lang: Lang) -> String {
        match self {
            Self::Api(e) => e.text(lang),
            Self::NotPdf => Msg::NotPdf.text(lang).to_owned(),
            Self::Dialog(detail) => format!("{}: {detail}", Msg::DialogFailed.text(lang)),
            Self::Write(detail) => format!("{}: {detail}", Msg::SaveFailed.text(lang)),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub enum PrintState {
    #[default]
    Idle,
    Working,
    Saved(PathBuf),
    Failed(PrintError),
}

/// One document at a time.
pub struct PrintController {
    pub state: PrintState,
    app: Entity<AppController>,
    task: Option<Task<()>>,
}

impl PrintController {
    pub fn new(app: Entity<AppController>) -> Self {
        Self { state: PrintState::Idle, app, task: None }
    }

    pub fn print(&mut self, document: Document, activity_id: String, title: &str, cx: &mut Context<Self>) {
        self.download(document.endpoint(&activity_id), files::pdf_name(document.short_name(), title), cx);
    }

    /// Downloads the PDF at `endpoint` and, once the server has answered, asks where to save it as `name`.
    pub fn download(&mut self, endpoint: String, name: String, cx: &mut Context<Self>) {
        if matches!(self.state, PrintState::Working) {
            return;
        }
        let Some(token) = self.app.read(cx).session.as_ref().map(|s| s.token.clone()) else { return };
        self.state = PrintState::Working;
        cx.notify();

        let app = self.app.clone();
        self.task = Some(cx.spawn(async move |this, cx| {
            // Download first: if the server refuses, no dialog appears
            let downloaded = cx.background_spawn(async move { ApiClient::new().with_token(token).get_bytes(&endpoint) }).await;
            let outcome = match downloaded {
                Err(error) if error.is_unauthorized() => {
                    app.update(cx, |app, cx| app.sign_out(cx));
                    return;
                }
                Err(error) => PrintState::Failed(PrintError::Api(error)),
                Ok(bytes) if !files::is_pdf(&bytes) => PrintState::Failed(PrintError::NotPdf),
                Ok(bytes) => {
                    let chosen = cx.update(|cx| cx.prompt_for_new_path(&files::save_dir(), Some(&name))).await;
                    match chosen {
                        Ok(Ok(Some(path))) => {
                            let target = path.clone();
                            match cx.background_spawn(async move { files::write(&target, &bytes) }).await {
                                Ok(()) => {
                                    cx.update(|cx| cx.open_with_system(&path));
                                    PrintState::Saved(path)
                                }
                                Err(error) => PrintState::Failed(PrintError::Write(error.to_string())),
                            }
                        }
                        // cancelled by the user
                        Ok(Ok(None)) => PrintState::Idle,
                        Ok(Err(error)) => PrintState::Failed(PrintError::Dialog(error.to_string())),
                        Err(error) => PrintState::Failed(PrintError::Dialog(error.to_string())),
                    }
                }
            };
            this.update(cx, |this, cx| {
                this.state = outcome;
                cx.notify();
            })
            .ok();
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controllers::academic::student::master::students::admitted;
    use crate::library::stub::serve;

    fn page(items: &str) -> &'static str {
        Box::leak(format!(r#"{{"data":[{items}],"total":1,"page":1,"page_size":20,"total_pages":1}}"#).into_boxed_str())
    }

    #[test]
    fn activities_resolve_the_student_once_then_page_through() {
        let students = page(r#"{"id":"s1","individual_id":"i1"},{"id":"s2","individual_id":"i1"}"#);
        let (base, server) = serve(&[("200 OK", students), ("200 OK", page(r#"{"id":"a1"}"#)), ("200 OK", page(""))]);
        let api = ApiClient::with_base(base);
        let fetch = activities(Some("i1".into()), Some("s2".into()));
        assert_eq!(fetch(&api, &Cursor::default()).unwrap().data.len(), 1);
        fetch(&api, &Cursor { page: 2, ..Default::default() }).unwrap();
        let requests = server.join().unwrap();
        assert!(requests[0].starts_with("GET /api/v1/academic/student/master/students?individual_id=i1&"), "{}", requests[0]);
        assert!(requests[1].contains("student-activities?student_id=s2&page=1&page_size=20"), "{}", requests[1]);
        assert!(requests[2].contains("student-activities?student_id=s2&page=2&"), "{}", requests[2]);
    }

    #[test]
    fn a_person_without_a_student_record_gets_an_empty_list() {
        let api = ApiClient::with_base("http://127.0.0.1:1".into());
        assert!(activities(None, None)(&api, &Cursor::default()).unwrap().data.is_empty());
        assert!(admitted(None)(&api, &Cursor::default()).unwrap().data.is_empty());
    }

    #[test]
    fn each_document_has_its_endpoint() {
        assert_eq!(Document::StudyPlan.endpoint("a1"), "academic/student/campaign/student-activities/print_activity_plan/a1");
        assert_eq!(Document::StudyResult.endpoint("a1"), "academic/student/campaign/student-activities/print_activity_result/a1");
    }

    #[test]
    fn institution_activities_scope_by_institution_and_search() {
        let (base, server) = serve(&[
            ("200 OK", r#"{"unit_id":"aa-01"}"#),
            ("200 OK", r#"{"institution_id":"bb-02"}"#),
            ("200 OK", page(r#"{"id":"a1","student_code":"2401","student_name":"Budi","academic_year_name":"2024 Ganjil","total_credit":20.0,"cumulative_index":3.5,"grand_cumulative_index":3.4,"status_name":"Aktif","is_lock":true}"#)),
        ]);
        let fetch = institution_activities(Some("dd-04".into()));
        let res = fetch(&ApiClient::with_base(base), &Cursor { search: "budi".into(), page: 1 }).unwrap();
        let requests = server.join().unwrap();
        assert!(requests[2].contains("institution_id=bb-02"), "{}", requests[2]);
        assert!(requests[2].contains("search=budi"), "{}", requests[2]);
        assert!(requests[2].contains("sort_by=student_code"), "{}", requests[2]);
        assert_eq!(res.data[0].student_code.as_deref(), Some("2401"));
        assert_eq!(res.data[0].student_name.as_deref(), Some("Budi"));
    }
}
