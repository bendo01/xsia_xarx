//! Prospective students (candidates) of an institution for the rectorat role.

use crate::controllers::AppController;
use crate::controllers::academic::candidate::master::candidates as data;
use crate::dtos::academic::candidate::master::Candidate;
use crate::library::i18n::Msg;
use crate::views::components::helpers::{column, dash, who};
use crate::views::components::list_screen::{ListLayout, ListScreen};
use gpui::{AnyView, AppContext, Context, Entity};

pub fn institution_candidates<V: 'static>(app: &Entity<AppController>, cx: &mut Context<V>) -> AnyView {
    let (_, staff_id) = who(app, cx);
    let layout = ListLayout {
        columns: |lang| {
            vec![
                column(Msg::FullName, lang, None),
                column(Msg::Code, lang, Some(140.)),
                column(Msg::SchoolName, lang, Some(260.)),
            ]
        },
        cells: |_, c: &Candidate, _| {
            vec![
                if c.name.is_empty() { "-".to_owned() } else { c.name.clone() },
                dash(c.code.as_ref()),
                dash(c.school_name.as_ref()),
            ]
        },
        search: Some(Msg::SearchName),
        open: None,
        empty: Msg::NoData,
    };
    cx.new(|cx| ListScreen::new(app.clone(), layout, data::institution_candidates(staff_id), cx)).into()
}
