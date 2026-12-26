//! Institution units (faculties, study programs, bureaus) for the rectorat role.

use crate::controllers::AppController;
use crate::controllers::institution::master::units as data;
use crate::dtos::institution::master::Unit;
use crate::library::i18n::Msg;
use crate::views::components::helpers::{column, dash, who};
use crate::views::components::list_screen::{ListLayout, ListScreen};
use gpui::{AnyView, AppContext, Context, Entity};

pub fn institution_units<V: 'static>(app: &Entity<AppController>, cx: &mut Context<V>) -> AnyView {
    let (_, staff_id) = who(app, cx);
    let layout = ListLayout {
        columns: |lang| {
            vec![
                column(Msg::Code, lang, Some(100.)),
                column(Msg::UnitName, lang, None),
                column(Msg::UnitType, lang, Some(200.)),
                column(Msg::Education, lang, Some(80.)),
                column(Msg::ParentUnit, lang, Some(200.)),
                column(Msg::Status, lang, Some(100.)),
            ]
        },
        cells: |_, u: &Unit, lang| {
            vec![
                dash(u.code.as_ref()),
                dash(u.name.as_ref()),
                dash(u.unit_type.as_ref().and_then(|t| t.name.as_ref())),
                dash(u.education.as_ref().and_then(|e| e.name.as_ref())),
                dash(u.parent.as_ref().and_then(|p| p.name.as_ref())),
                if u.is_active { Msg::Active } else { Msg::Inactive }.text(lang).to_owned(),
            ]
        },
        search: Some(Msg::SearchName),
        open: None,
        empty: Msg::NoData,
    };
    cx.new(|cx| ListScreen::new(app.clone(), layout, data::institution_units(staff_id), cx)).into()
}
