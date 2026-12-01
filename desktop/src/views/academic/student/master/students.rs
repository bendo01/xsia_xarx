//! Student lists: an institution's students, and a person's admitted records.

use crate::controllers::AppController;
use crate::controllers::academic::student::master::students as data;
use crate::dtos::academic::student::Student;
use crate::library::i18n::Msg;
use crate::views::components::helpers::{column, dash, who};
use crate::views::components::list_screen::{ListLayout, ListScreen};
use gpui::{AnyView, AppContext, Context, Entity};

pub fn institution_students<V: 'static>(app: &Entity<AppController>, cx: &mut Context<V>) -> AnyView {
    let (_, staff_id) = who(app, cx);
    let layout = ListLayout {
        columns: |lang| {
            vec![
                column(Msg::StudentNumber, lang, Some(140.)),
                column(Msg::Student, lang, None),
                column(Msg::StudyProgram, lang, Some(240.)),
                column(Msg::Status, lang, Some(110.)),
            ]
        },
        cells: |_, s: &Student, _| vec![s.code.clone(), s.name.clone(), dash(s.unit_name.as_ref()), dash(s.status_name.as_ref())],
        search: Some(Msg::SearchStudent),
        open: None,
        empty: Msg::NoData,
    };
    cx.new(|cx| ListScreen::new(app.clone(), layout, data::institution_students(staff_id), cx)).into()
}

pub fn admitted_students<V: 'static>(app: &Entity<AppController>, cx: &mut Context<V>) -> AnyView {
    let (individual_id, _) = who(app, cx);
    let layout = ListLayout {
        columns: |lang| {
            vec![
                column(Msg::StudentNumber, lang, Some(130.)),
                column(Msg::FullName, lang, None),
                column(Msg::StudyProgram, lang, Some(180.)),
                column(Msg::AdmissionPath, lang, Some(150.)),
                column(Msg::RegistrationDate, lang, Some(130.)),
                column(Msg::Status, lang, Some(100.)),
            ]
        },
        cells: |_, s: &Student, _| {
            vec![
                s.code.clone(),
                s.name.clone(),
                dash(s.unit_name.as_ref()),
                dash(s.selection_type_name.as_ref()),
                dash(s.registered.as_ref()),
                dash(s.status_name.as_ref()),
            ]
        },
        search: Some(Msg::SearchStudent),
        open: None,
        empty: Msg::NoData,
    };
    cx.new(|cx| ListScreen::new(app.clone(), layout, data::admitted(individual_id), cx)).into()
}
