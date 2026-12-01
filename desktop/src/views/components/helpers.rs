//! Small things every list screen needs.

use crate::controllers::AppController;
use crate::library::i18n::{Lang, Msg};
use crate::views::components::table::Column;
use gpui::Entity;

pub fn dash(value: Option<&String>) -> String {
    value.filter(|v| !v.is_empty()).cloned().unwrap_or_else(|| "-".to_owned())
}

pub fn column(title: Msg, lang: Lang, width: Option<f32>) -> Column {
    (title.text(lang).into(), width)
}

/// The signed-in person and the record behind the active role.
pub fn who(app: &Entity<AppController>, cx: &gpui::App) -> (Option<String>, Option<String>) {
    let session = app.read(cx).session.as_ref();
    let individual = session.and_then(|s| s.user.individual_id.clone());
    let roleable = session.and_then(|s| s.active_role()).and_then(|r| r.roleable_id.clone());
    (individual, roleable)
}
