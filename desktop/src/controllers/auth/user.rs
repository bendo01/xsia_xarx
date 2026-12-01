use crate::controllers::AppController;
use crate::library::i18n::{Lang, Msg};
use crate::dtos::auth::LoginRequest;
use crate::services::api::{ApiClient, ApiError, ErrorKind};
use gpui::{AppContext, Context, Entity, Task};

#[derive(Debug, Clone)]
pub enum AuthError {
    CredentialsRequired,
    Api(ApiError),
}

impl AuthError {
    pub fn text(&self, lang: Lang) -> String {
        match self {
            Self::CredentialsRequired => Msg::CredentialsRequired.text(lang).to_owned(),
            Self::Api(e) if e.kind == ErrorKind::Rejected && e.server_message.is_none() && e.is_unauthorized() => {
                Msg::InvalidCredentials.text(lang).to_owned()
            }
            Self::Api(e) => e.text(lang),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct AuthState {
    pub loading: bool,
    pub error: Option<AuthError>,
}

/// Handles the login flow and reports the outcome to the `AppController`.
pub struct AuthController {
    pub state: AuthState,
    pub app: Entity<AppController>,
    task: Option<Task<()>>,
}

impl AuthController {
    pub fn new(app: Entity<AppController>) -> Self {
        Self { state: AuthState::default(), app, task: None }
    }

    pub fn dismiss_error(&mut self, cx: &mut Context<Self>) {
        self.state.error = None;
        cx.notify();
    }

    pub fn login(&mut self, email: String, password: String, cx: &mut Context<Self>) {
        if self.state.loading {
            return;
        }
        if email.trim().is_empty() || password.is_empty() {
            self.state.error = Some(AuthError::CredentialsRequired);
            cx.notify();
            return;
        }
        self.state = AuthState { loading: true, error: None };
        cx.notify();

        let req = LoginRequest { email, password };
        let app = self.app.clone();
        self.task = Some(cx.spawn(async move |this, cx| {
            let result = cx.background_spawn(async move { ApiClient::new().login(&req) }).await;
            this.update(cx, |this, cx| {
                this.state.loading = false;
                match result {
                    Ok(res) => app.update(cx, |app, cx| app.sign_in(res.into(), cx)),
                    Err(error) => this.state.error = Some(AuthError::Api(error)),
                }
                cx.notify();
            })
            .ok();
        }));
    }
}
