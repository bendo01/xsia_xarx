//! The academic advisers list.

use crate::controllers::AppController;
use crate::controllers::academic::student::adviser::counsellors as data;
use crate::dtos::academic::student::Adviser;
use crate::library::i18n::Msg;
use crate::views::components::helpers::{column, dash};
use crate::views::components::list_screen::{ListLayout, ListScreen};
use gpui::{AnyView, AppContext, Context, Entity};

pub fn advisers<V: 'static>(app: &Entity<AppController>, cx: &mut Context<V>) -> AnyView {
    let layout = ListLayout {
        columns: |lang| {
            vec![
                column(Msg::AdviserName, lang, None),
                column(Msg::Nidn, lang, Some(130.)),
                column(Msg::DecreeNumber, lang, Some(220.)),
                column(Msg::DecreeDate, lang, Some(120.)),
            ]
        },
        cells: |_, a: &Adviser, _| {
            vec![dash(a.lecturer_name.as_ref()), dash(a.lecturer_nidn.as_ref()), dash(a.decree_number.as_ref()), dash(a.decree_date.as_ref())]
        },
        search: None,
        open: None,
        empty: Msg::NoData,
    };
    cx.new(|cx| ListScreen::new(app.clone(), layout, data::advisers(), cx)).into()
}
