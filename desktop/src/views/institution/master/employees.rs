//! Institution employees for the rectorat role.

use crate::controllers::AppController;
use crate::controllers::institution::master::employees as data;
use crate::dtos::institution::master::Employee;
use crate::library::i18n::Msg;
use crate::views::components::helpers::{column, dash, who};
use crate::views::components::list_screen::{ListLayout, ListScreen};
use gpui::{AnyView, AppContext, Context, Entity};

pub fn institution_employees<V: 'static>(app: &Entity<AppController>, cx: &mut Context<V>) -> AnyView {
    let (_, staff_id) = who(app, cx);
    let layout = ListLayout {
        columns: |lang| {
            vec![
                column(Msg::FullName, lang, None),
                column(Msg::Code, lang, Some(130.)),
                column(Msg::DecreeNo, lang, Some(180.)),
                column(Msg::Status, lang, Some(100.)),
            ]
        },
        cells: |_, e: &Employee, lang| {
            vec![
                if e.name.is_empty() { "-".to_owned() } else { e.name.clone() },
                if e.code.is_empty() { "-".to_owned() } else { e.code.clone() },
                dash(e.decree_number.as_ref()),
                if e.is_active { Msg::Active } else { Msg::Inactive }.text(lang).to_owned(),
            ]
        },
        search: Some(Msg::SearchName),
        open: None,
        empty: Msg::NoData,
    };
    cx.new(|cx| ListScreen::new(app.clone(), layout, data::institution_employees(staff_id), cx)).into()
}
