//! Grading one class through `teaches/{id}/grade-sheet`. The server decides who may grade, computes every final mark
//! and grade and refuses final rows; every action answers with the sheet as it now stands.

use crate::controllers::AppController;
use crate::dtos::academic::campaign::transaction::grade_sheet::{GradeSheet, RowInput, SaveResult};
use crate::library::i18n::{Lang, Msg};
use crate::services::api::{ApiClient, ApiError};
use gpui::{AppContext, Context, Entity, Task};
use serde_json::json;

fn sheet_path(teach_id: &str) -> String {
    format!("academic/campaign/transaction/teaches/{teach_id}/grade-sheet")
}

#[derive(Debug, Clone)]
pub enum Action {
    Load,
    /// Give the class its default components
    Seed,
    Save(Vec<RowInput>),
    /// Make every grade final
    Finalise,
}

impl Action {
    fn failure(&self) -> Msg {
        match self {
            Self::Load => Msg::LoadFailed,
            Self::Seed => Msg::SeedFailed,
            Self::Save(_) => Msg::SaveMarksFailed,
            Self::Finalise => Msg::FinaliseFailed,
        }
    }
}

/// The sheet after an action and, for a save, how many rows were saved and refused
struct Outcome {
    sheet: GradeSheet,
    saved: Option<(usize, usize)>,
}

/// Blocking: runs on the background executor.
fn perform(api: &ApiClient, teach_id: &str, action: &Action) -> Result<Outcome, ApiError> {
    let path = sheet_path(teach_id);
    let sheet = |sheet| Outcome { sheet, saved: None };
    match action {
        Action::Load => api.get(&path, &[]).map(sheet),
        Action::Seed => api.post(&format!("{path}/components")).map(sheet),
        Action::Finalise => api.post(&format!("{path}/lock")).map(sheet),
        Action::Save(rows) => {
            let result: SaveResult = api.put_json(&path, &json!({ "rows": rows }))?;
            Ok(Outcome { saved: Some((result.saved.len(), result.failed.len())), sheet: result.sheet })
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct GradeState {
    pub loading: bool,
    /// An action is on its way; no other may start
    pub busy: bool,
    pub sheet: Option<GradeSheet>,
    /// Changes every time a sheet arrives, so the screen refills its inputs
    pub generation: u64,
    /// The last action that failed
    pub failed: Option<(Msg, ApiError)>,
    /// Rows saved and refused by the last save
    pub saved: Option<(usize, usize)>,
    /// The first click on "finalise" was made; the second confirms
    pub confirm_finalise: bool,
}

impl GradeState {
    pub fn failure_text(&self, lang: Lang) -> Option<String> {
        self.failed.as_ref().map(|(what, error)| format!("{} {}", what.text(lang), error.text(lang)))
    }
}

pub struct GradeController {
    pub state: GradeState,
    app: Entity<AppController>,
    teach_id: String,
    task: Option<Task<()>>,
}

impl GradeController {
    pub fn new(app: Entity<AppController>, teach_id: String) -> Self {
        Self { state: GradeState::default(), app, teach_id, task: None }
    }

    pub fn load(&mut self, cx: &mut Context<Self>) {
        self.run(Action::Load, cx);
    }

    pub fn seed(&mut self, cx: &mut Context<Self>) {
        self.run(Action::Seed, cx);
    }

    pub fn save(&mut self, rows: Vec<RowInput>, cx: &mut Context<Self>) {
        if !rows.is_empty() {
            self.run(Action::Save(rows), cx);
        }
    }

    /// The first call asks for confirmation, the second finalises.
    pub fn finalise(&mut self, cx: &mut Context<Self>) {
        if self.state.confirm_finalise {
            self.run(Action::Finalise, cx);
        } else {
            self.state.confirm_finalise = true;
            cx.notify();
        }
    }

    fn run(&mut self, action: Action, cx: &mut Context<Self>) {
        if self.state.busy {
            return;
        }
        let Some(token) = self.app.read(cx).session.as_ref().map(|s| s.token.clone()) else { return };
        self.state.busy = true;
        self.state.loading = matches!(action, Action::Load);
        self.state.failed = None;
        self.state.saved = None;
        self.state.confirm_finalise = false;
        cx.notify();

        let teach_id = self.teach_id.clone();
        let app = self.app.clone();
        self.task = Some(cx.spawn(async move |this, cx| {
            let (action, result) = cx
                .background_spawn(async move {
                    let api = ApiClient::new().with_token(token);
                    let result = perform(&api, &teach_id, &action);
                    (action, result)
                })
                .await;
            this.update(cx, |this, cx| {
                this.state.busy = false;
                this.state.loading = false;
                match result {
                    Ok(outcome) => {
                        this.state.sheet = Some(outcome.sheet);
                        this.state.generation += 1;
                        this.state.saved = outcome.saved;
                    }
                    Err(error) if error.is_unauthorized() => app.update(cx, |app, cx| app.sign_out(cx)),
                    Err(error) => this.state.failed = Some((action.failure(), error)),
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
    use crate::dtos::academic::campaign::transaction::grade_sheet::ComponentMark;
    use crate::library::stub::serve;
    use serde_json::Value;

    const SHEET: &str = r#"{"teach_id":"t1","total_weight":100.0,"evaluations":[{"id":"e1","name":"UAS","weight":100.0,"thread":1}],"scale":[],"rows":[]}"#;

    #[test]
    fn every_action_goes_to_the_grade_sheet() {
        let saved = r#"{"saved":["d1"],"failed":["d2"],"sheet":{"teach_id":"t1","rows":[]}}"#;
        let (base, server) = serve(&[("200 OK", SHEET), ("200 OK", SHEET), ("200 OK", saved), ("200 OK", SHEET)]);
        let api = ApiClient::with_base(base);
        let row = RowInput { detail_activity_id: "d1".into(), marks: vec![ComponentMark { evaluation_id: "e1".into(), mark: 80.0 }] };

        assert_eq!(perform(&api, "t1", &Action::Load).unwrap().sheet.evaluations.len(), 1);
        perform(&api, "t1", &Action::Seed).unwrap();
        assert_eq!(perform(&api, "t1", &Action::Save(vec![row])).unwrap().saved, Some((1, 1)));
        perform(&api, "t1", &Action::Finalise).unwrap();

        let requests = server.join().unwrap();
        let path = "/api/v1/academic/campaign/transaction/teaches/t1/grade-sheet";
        assert!(requests[0].starts_with(&format!("GET {path} ")), "{}", requests[0]);
        assert!(requests[1].starts_with(&format!("POST {path}/components ")), "{}", requests[1]);
        assert!(requests[2].starts_with(&format!("PUT {path} ")), "{}", requests[2]);
        assert!(requests[3].starts_with(&format!("POST {path}/lock ")), "{}", requests[3]);
        let sent: Value = serde_json::from_str(requests[2].split("\r\n\r\n").nth(1).unwrap()).unwrap();
        assert_eq!(sent, json!({ "rows": [{ "detail_activity_id": "d1", "marks": [{ "evaluation_id": "e1", "mark": 80.0 }] }] }));
    }
}
