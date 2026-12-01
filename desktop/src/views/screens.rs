//! Columns and data of each list screen.

use crate::controllers::{AppController, rectorat, student_data};
use crate::i18n::{Lang, Msg};
use crate::models::academic::student::{Adviser, Student};
use crate::views::list_screen::{ListLayout, ListScreen};
use crate::views::table::Column;
use gpui::{AnyView, AppContext, Context, Entity};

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

pub fn rectorat_students<V: 'static>(app: &Entity<AppController>, cx: &mut Context<V>) -> AnyView {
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
    cx.new(|cx| ListScreen::new(app.clone(), layout, rectorat::students(staff_id), cx)).into()
}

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
    cx.new(|cx| ListScreen::new(app.clone(), layout, student_data::advisers(), cx)).into()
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
    cx.new(|cx| ListScreen::new(app.clone(), layout, student_data::admitted(individual_id), cx)).into()
}
