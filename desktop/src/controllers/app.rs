use crate::library::i18n::Lang;
use crate::models::auth::Session;
use crate::dtos::auth::User;
use crate::models::auth::RoleKey;
use crate::models::navigation::{Screen, menu};
use crate::services::api::{ApiClient, ApiError};
use gpui::{AppContext, Context, Task};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Login,
    Main,
}

/// The first screen of a role's menu.
fn home(role: RoleKey) -> Screen {
    menu(role)[0]
}

/// Owns the session, the language and navigation.
pub struct AppController {
    pub route: Route,
    pub screen: Screen,
    pub lang: Lang,
    pub session: Option<Session>,
    pub switching_role: bool,
    pub role_error: Option<ApiError>,
    task: Option<Task<()>>,
}

impl Default for AppController {
    fn default() -> Self {
        Self::new()
    }
}

impl AppController {
    pub fn new() -> Self {
        Self { route: Route::Login, screen: Screen::Dashboard, lang: Lang::default(), session: None, switching_role: false, role_error: None, task: None }
    }

    pub fn role_key(&self) -> RoleKey {
        self.session.as_ref().map_or(RoleKey::Other, Session::role_key)
    }

    pub fn sign_in(&mut self, session: Session, cx: &mut Context<Self>) {
        self.screen = home(session.role_key());
        self.session = Some(session);
        self.route = Route::Main;
        cx.notify();
    }

    pub fn sign_out(&mut self, cx: &mut Context<Self>) {
        self.session = None;
        self.route = Route::Login;
        self.switching_role = false;
        self.role_error = None;
        self.task = None;
        cx.notify();
    }

    pub fn navigate(&mut self, screen: Screen, cx: &mut Context<Self>) {
        self.screen = screen;
        cx.notify();
    }

    pub fn toggle_lang(&mut self, cx: &mut Context<Self>) {
        self.lang = self.lang.toggled();
        cx.notify();
    }

    /// Tells the server about the new role and, only if it agrees, shows that role's home.
    pub fn switch_role(&mut self, role_id: String, cx: &mut Context<Self>) {
        let Some(session) = &self.session else { return };
        if self.switching_role || session.active_role().is_some_and(|r| r.id == role_id) {
            return;
        }
        let api = ApiClient::new().with_token(session.token.clone());
        self.switching_role = true;
        self.role_error = None;
        cx.notify();

        self.task = Some(cx.spawn(async move |this, cx| {
            let path = format!("user/set_current_role/{role_id}");
            let result = cx.background_spawn(async move { api.post::<User>(&path) }).await;
            this.update(cx, |this, cx| {
                this.switching_role = false;
                match result {
                    Ok(_) => {
                        if let Some(session) = &mut this.session {
                            session.user.current_role_id = Some(role_id);
                            this.screen = home(session.role_key());
                        }
                    }
                    Err(error) if error.is_unauthorized() => this.sign_out(cx),
                    Err(error) => this.role_error = Some(error),
                }
                cx.notify();
            })
            .ok();
        }));
    }
}
