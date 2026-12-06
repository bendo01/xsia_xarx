//! A student's attendance by QR: the code the lecturer shows is sent to `attendance-scan`, and the server decides
//! whether it is current, whether the class is open and whether the student is enrolled in it.

use crate::controllers::AppController;
use crate::dtos::academic::campaign::transaction::attendance::{ScanResult, clean_token};
use crate::library::i18n::Lang;
use crate::services::api::{ApiClient, ApiError};
use gpui::{AppContext, Context, Entity, Task};
use serde_json::json;

/// Blocking: runs on the background executor.
fn scan(api: &ApiClient, token: &str) -> Result<ScanResult, ApiError> {
    api.post_json("academic/campaign/transaction/attendance-scan", &json!({ "token": token }))
}

#[derive(Debug, Clone, Default)]
pub enum ScanState {
    #[default]
    Idle,
    Sending,
    Recorded(ScanResult),
    Failed(ApiError),
}

impl ScanState {
    pub fn failure_text(&self, lang: Lang) -> Option<String> {
        match self {
            Self::Failed(error) => Some(error.text(lang)),
            _ => None,
        }
    }
}

pub struct ScanController {
    pub state: ScanState,
    app: Entity<AppController>,
    task: Option<Task<()>>,
}

impl ScanController {
    pub fn new(app: Entity<AppController>) -> Self {
        Self { state: ScanState::Idle, app, task: None }
    }

    /// Sends what was pasted; an empty code is not sent.
    pub fn send(&mut self, pasted: &str, cx: &mut Context<Self>) {
        let token = clean_token(pasted);
        if token.is_empty() || matches!(self.state, ScanState::Sending) {
            return;
        }
        let Some(session) = self.app.read(cx).session.as_ref().map(|s| s.token.clone()) else { return };
        self.state = ScanState::Sending;
        cx.notify();

        let app = self.app.clone();
        self.task = Some(cx.spawn(async move |this, cx| {
            let result = cx.background_spawn(async move { scan(&ApiClient::new().with_token(session), &token) }).await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(done) => this.state = ScanState::Recorded(done),
                    Err(error) if error.is_unauthorized() => app.update(cx, |app, cx| app.sign_out(cx)),
                    Err(error) => this.state = ScanState::Failed(error),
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
    use serde_json::Value;

    #[test]
    fn the_code_goes_to_the_scan_endpoint() {
        let done = r#"{"meeting_id":"m1","teach_id":"t1","sequence":2,"attend_type":{"id":"a","code":1,"alphabet_code":"H","name":"Hadir"}}"#;
        let (base, server) = serve(&[("200 OK", done), ("400 Bad Request", r#"{"message":"Invalid or expired QR code"}"#)]);
        let api = ApiClient::with_base(base);
        let result = scan(&api, "abc123").unwrap();
        assert_eq!((result.sequence, result.attend_type.name.as_str()), (2, "Hadir"));
        let refused = scan(&api, "old").err().unwrap();
        assert_eq!((refused.status, refused.text(Lang::En)), (Some(400), "Invalid or expired QR code".to_owned()));

        let requests = server.join().unwrap();
        assert!(requests[0].starts_with("POST /api/v1/academic/campaign/transaction/attendance-scan "), "{}", requests[0]);
        let sent: Value = serde_json::from_str(requests[0].split("\r\n\r\n").nth(1).unwrap()).unwrap();
        assert_eq!(sent, json!({ "token": "abc123" }));
    }
}
