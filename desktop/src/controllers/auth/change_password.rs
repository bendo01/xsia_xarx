//! Password change for the signed-in user (`POST change-password`).

use crate::controllers::AppController;
use crate::library::i18n::{Lang, Msg};
use crate::services::api::{ApiClient, ApiError};
use gpui::{AppContext, Context, Entity, Task};
use serde::Deserialize;
use serde_json::json;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PasswordError {
    AllRequired,
    TooShort,
    Mismatch,
    Api(ApiError),
}

impl PasswordError {
    pub fn text(&self, lang: Lang) -> String {
        match self {
            Self::AllRequired => Msg::AllFieldsRequired.text(lang).to_owned(),
            Self::TooShort => Msg::PasswordTooShort.text(lang).to_owned(),
            Self::Mismatch => Msg::PasswordsDoNotMatch.text(lang).to_owned(),
            Self::Api(e) => e.text(lang),
        }
    }
}

#[derive(Debug, Default, Deserialize)]
struct MessageBody {
    #[serde(default)]
    message: Option<String>,
}

/// Validates locally before sending, mirroring `web_app/src/routes/account/change-password.tsx`.
pub fn validate(current: &str, next: &str, confirm: &str) -> Result<(), PasswordError> {
    if current.is_empty() || next.is_empty() || confirm.is_empty() {
        return Err(PasswordError::AllRequired);
    }
    if next.chars().count() < 6 {
        return Err(PasswordError::TooShort);
    }
    if next != confirm {
        return Err(PasswordError::Mismatch);
    }
    Ok(())
}

/// Blocking: runs on the background executor.
pub fn submit_change(api: &ApiClient, current_password: &str, new_password: &str) -> Result<Option<String>, ApiError> {
    let body = json!({ "current_password": current_password, "new_password": new_password });
    let res: MessageBody = api.post_json("change-password", &body)?;
    Ok(res.message.filter(|m| !m.trim().is_empty()))
}

#[derive(Debug, Clone, Default)]
pub struct ChangePasswordState {
    pub loading: bool,
    pub error: Option<PasswordError>,
    /// Server message when available, otherwise `None` (the view falls back to `Msg::PasswordChanged`).
    pub success: Option<Option<String>>,
    /// Incremented after a successful change so the view clears the three inputs once.
    pub cleared: u64,
}

pub struct ChangePasswordController {
    pub state: ChangePasswordState,
    app: Entity<AppController>,
    task: Option<Task<()>>,
}

impl ChangePasswordController {
    pub fn new(app: Entity<AppController>) -> Self {
        Self { state: ChangePasswordState::default(), app, task: None }
    }

    pub fn submit(&mut self, current: String, next: String, confirm: String, cx: &mut Context<Self>) {
        if self.state.loading {
            return;
        }
        let Some(token) = self.app.read(cx).session.as_ref().map(|s| s.token.clone()) else { return };
        if let Err(err) = validate(&current, &next, &confirm) {
            self.state.error = Some(err);
            self.state.success = None;
            cx.notify();
            return;
        }
        self.state.loading = true;
        self.state.error = None;
        self.state.success = None;
        cx.notify();

        let app = self.app.clone();
        self.task = Some(cx.spawn(async move |this, cx| {
            let result = cx.background_spawn(async move { submit_change(&ApiClient::new().with_token(token), &current, &next) }).await;
            this.update(cx, |this, cx| {
                this.state.loading = false;
                match result {
                    Ok(message) => {
                        this.state.success = Some(message);
                        this.state.cleared += 1;
                    }
                    Err(error) if error.is_unauthorized() => app.update(cx, |app, cx| app.sign_out(cx)),
                    Err(error) => this.state.error = Some(PasswordError::Api(error)),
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

    #[test]
    fn validates_required_length_and_confirmation() {
        assert_eq!(validate("", "secret1", "secret1"), Err(PasswordError::AllRequired));
        assert_eq!(validate("old", "12345", "12345"), Err(PasswordError::TooShort));
        assert_eq!(validate("old", "secret1", "secret2"), Err(PasswordError::Mismatch));
        assert_eq!(validate("old", "secret1", "secret1"), Ok(()));
    }

    #[test]
    fn posts_current_and_new_password_with_token() {
        let (base, server) = serve(&[
            ("200 OK", r#"{"message":"Password has been successfully changed."}"#),
            ("400 Bad Request", r#"{"error":{"brief":"Current password is incorrect"}}"#),
        ]);
        let api = ApiClient::with_base(base).with_token("tok");
        assert_eq!(submit_change(&api, "old", "new123").unwrap().as_deref(), Some("Password has been successfully changed."));
        let err = submit_change(&api, "wrong", "new123").unwrap_err();
        let requests = server.join().unwrap();
        assert!(requests[0].starts_with("POST /api/v1/change-password "), "{}", requests[0]);
        assert!(requests[0].to_lowercase().contains("authorization: bearer tok"), "{}", requests[0]);
        assert!(requests[0].contains(r#""current_password":"old""#), "{}", requests[0]);
        assert!(requests[0].contains(r#""new_password":"new123""#), "{}", requests[0]);
        assert_eq!(err.server_message.as_deref(), Some("Current password is incorrect"));
    }
}
