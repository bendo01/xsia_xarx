//! Downloads a semester document, asks where to keep it, and opens it.

use crate::controllers::AppController;
use crate::i18n::{Lang, Msg};
use crate::services::api::{ApiClient, ApiError};
use crate::services::files;
use gpui::{AppContext, Context, Entity, Task};
use std::path::PathBuf;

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
        if matches!(self.state, PrintState::Working) {
            return;
        }
        let Some(token) = self.app.read(cx).session.as_ref().map(|s| s.token.clone()) else { return };
        let name = files::pdf_name(document.short_name(), title);
        self.state = PrintState::Working;
        cx.notify();

        let app = self.app.clone();
        self.task = Some(cx.spawn(async move |this, cx| {
            // Download first: if the server refuses, no dialog appears
            let downloaded = cx.background_spawn(async move { ApiClient::new().with_token(token).get_bytes(&document.endpoint(&activity_id)) }).await;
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

    #[test]
    fn each_document_has_its_endpoint() {
        assert_eq!(Document::StudyPlan.endpoint("a1"), "academic/student/campaign/student-activities/print_activity_plan/a1");
        assert_eq!(Document::StudyResult.endpoint("a1"), "academic/student/campaign/student-activities/print_activity_result/a1");
    }
}
