//! The lecturer's home: identity, teaching figures, teaching per academic year, biodata, employment and the rank
//! and group history. Mirrors `web_app/src/components/lecturer/LecturerProfileView.tsx`, with tables in place of charts.

use crate::controllers::academic::lecturer::master::lecturers::LecturerProfileController;
use crate::dtos::academic::lecturer::{History, Lecturer, YearLoad};
use crate::dtos::person::{Individual, full_name};
use crate::library::i18n::{Lang, Msg};
use crate::views::components::helpers::column;
use crate::views::components::table::{Column, table};
use crate::views::components::widgets::{button, note};
use gpui::{App, Div, Entity, FontWeight, colors::Colors, div, prelude::*, px};

/// Whole numbers without decimals, others with one
fn number(value: f64) -> String {
    if value.fract() == 0.0 { format!("{value:.0}") } else { format!("{value:.1}") }
}

/// The date part of a date or timestamp
fn date(value: Option<&String>) -> String {
    value.map(|v| v.trim()).filter(|v| !v.is_empty()).map_or_else(|| "-".to_owned(), |v| v.chars().take(10).collect())
}

fn or_dash(value: Option<&str>) -> String {
    value.map(str::trim).filter(|v| !v.is_empty()).unwrap_or("-").to_owned()
}

pub fn lecturer_panel(controller: &Entity<LecturerProfileController>, lang: Lang, colors: &Colors, cx: &App) -> impl IntoElement {
    let state = controller.read(cx).state.clone();
    let panel = div().id("lecturer-panel").size_full().overflow_y_scroll().flex().flex_col().gap_4();

    if state.loading {
        return panel.child(note(Msg::Loading.text(lang), colors));
    }
    if let Some(error) = state.error {
        let controller = controller.clone();
        return panel.child(div().text_sm().text_color(gpui::red()).child(error.text(lang))).child(
            button("lecturer-retry", Msg::Retry.text(lang), true, colors).on_click(move |_, _, cx| controller.update(cx, |c, cx| c.load(cx))),
        );
    }
    let lecturer = state.lecturer.as_ref();
    let panel = panel.child(heading(state.individual.as_ref(), lecturer, lang, colors));
    let Some(lecturer) = lecturer else {
        let panel = panel.child(note(Msg::NoLecturer.text(lang), colors));
        return match &state.individual {
            Some(person) => panel.child(biodata(person, lang, colors)),
            None => panel,
        };
    };
    let panel = panel.child(stats(lecturer, lang, colors)).child(yearly(&lecturer.yearly_load(), lang, colors));
    let panel = match &state.individual {
        Some(person) => panel.child(biodata(person, lang, colors)),
        None => panel,
    };
    panel
        .child(employment(lecturer, lang, colors))
        .child(history(Msg::AcademicRank, &lecturer.academic_ranks, lang, colors))
        .child(history(Msg::AcademicGroup, &lecturer.academic_groups, lang, colors))
}

fn heading(person: Option<&Individual>, lecturer: Option<&Lecturer>, lang: Lang, colors: &Colors) -> Div {
    let name = match (person, lecturer) {
        (Some(person), _) => person.full_name(),
        (None, Some(l)) => full_name(l.name.as_deref().unwrap_or(&l.code), l.front_title.as_deref(), l.last_title.as_deref()),
        (None, None) => "-".to_owned(),
    };
    let details = lecturer.map(|l| format!("{}: {} · {}", Msg::Nidn.text(lang), l.code, or_dash(l.unit())));
    let status = lecturer.and_then(Lecturer::status).map(|s| {
        div().px_2().rounded_full().border_1().border_color(colors.border).text_xs().child(s.to_owned())
    });
    div()
        .flex()
        .items_start()
        .gap_4()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).child(name))
                .children(details.map(|d| note(d, colors))),
        )
        .children(status)
}

fn stats(lecturer: &Lecturer, lang: Lang, colors: &Colors) -> Div {
    let stat = |label: Msg, value: String| {
        div()
            .flex_1()
            .min_w(px(160.))
            .p_3()
            .rounded_lg()
            .border_1()
            .border_color(colors.border)
            .child(note(label.text(lang), colors).text_xs())
            .child(div().text_xl().font_weight(FontWeight::SEMIBOLD).child(value))
    };
    div()
        .flex()
        .flex_wrap()
        .gap_3()
        .child(stat(Msg::AssignedClasses, lecturer.assigned_teaches.len().to_string()))
        .child(stat(Msg::TotalTeachingCredits, number(lecturer.total_credits())))
        .child(stat(Msg::AcademicRank, or_dash(lecturer.rank())))
        .child(stat(Msg::AcademicGroup, or_dash(lecturer.group())))
}

fn section(title: Msg, lang: Lang, body: impl IntoElement) -> Div {
    div().flex().flex_col().gap_1().child(div().font_weight(FontWeight::SEMIBOLD).child(title.text(lang))).child(body)
}

/// Label and value pairs, one per line
fn fields(rows: Vec<(Msg, String)>, lang: Lang, colors: &Colors) -> Div {
    div().flex().flex_col().children(rows.into_iter().map(|(label, value)| {
        div()
            .flex()
            .gap_3()
            .py_1()
            .border_b_1()
            .border_color(colors.border)
            .text_sm()
            .child(div().w(px(220.)).flex_none().text_color(colors.disabled).child(label.text(lang)))
            .child(div().flex_1().min_w_0().child(value))
    }))
}

fn yearly(years: &[YearLoad], lang: Lang, colors: &Colors) -> Div {
    if years.is_empty() {
        return section(Msg::TeachingPerYear, lang, note(Msg::NoTeachingYears.text(lang), colors));
    }
    let columns: [Column; 5] = [
        column(Msg::AcademicYear, lang, None),
        column(Msg::AssignedClasses, lang, Some(150.)),
        column(Msg::Credits, lang, Some(70.)),
        column(Msg::PlannedSessions, lang, Some(130.)),
        column(Msg::RealizedSessions, lang, Some(130.)),
    ];
    let rows = years
        .iter()
        .map(|y| {
            let name = match (&y.name, y.code) {
                (Some(name), _) => name.clone(),
                (None, Some(code)) => format!("{} {code}", Msg::AcademicYear.text(lang)),
                (None, None) => Msg::AcademicYear.text(lang).to_owned(),
            };
            vec![name, y.classes.to_string(), number(y.credits), y.planned.to_string(), y.realized.to_string()]
        })
        .collect();
    section(Msg::TeachingPerYear, lang, table(&columns, rows, colors))
}

fn biodata(person: &Individual, lang: Lang, colors: &Colors) -> Div {
    let mut rows = vec![
        (Msg::FullName, person.full_name()),
        (Msg::BirthPlaceDate, or_dash(person.birth().as_deref())),
        (Msg::Gender, or_dash(person.gender_name())),
        (Msg::Religion, or_dash(person.religion_name())),
    ];
    rows.extend(person.electronic_mails.iter().map(|e| (Msg::EmailAddress, e.value.clone())));
    rows.extend(person.phones.iter().map(|p| (Msg::PhoneNumber, p.value.clone())));
    section(Msg::Biodata, lang, fields(rows, lang, colors))
}

fn employment(lecturer: &Lecturer, lang: Lang, colors: &Colors) -> Div {
    let rows = vec![
        (Msg::Nidn, lecturer.code.clone()),
        (Msg::Nuptk, or_dash(lecturer.nuptk.as_deref())),
        (Msg::StudyProgramUnit, or_dash(lecturer.unit())),
        (Msg::AcademicStatus, or_dash(lecturer.status())),
        (Msg::Contract, or_dash(lecturer.contract())),
    ];
    section(Msg::AcademicEmployment, lang, fields(rows, lang, colors))
}

fn history(title: Msg, rows: &[History], lang: Lang, colors: &Colors) -> Div {
    if rows.is_empty() {
        return section(title, lang, note(Msg::NoHistory.text(lang), colors));
    }
    let columns: [Column; 4] = [
        column(title, lang, None),
        column(Msg::DecreeNo, lang, Some(200.)),
        column(Msg::StartDate, lang, Some(120.)),
        column(Msg::EndDate, lang, Some(120.)),
    ];
    let cells = rows
        .iter()
        .map(|h| {
            let end = match h.end_date.as_ref() {
                Some(_) => date(h.end_date.as_ref()),
                None => Msg::Present.text(lang).to_owned(),
            };
            vec![or_dash(h.name.as_deref()), or_dash(h.decree_number.as_deref()), date(h.start_date.as_ref()), end]
        })
        .collect();
    section(title, lang, table(&columns, cells, colors))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_dates_read_short() {
        assert_eq!((number(24.0), number(2.5)), ("24".to_owned(), "2.5".to_owned()));
        assert_eq!(date(Some(&"2024-05-01T08:00:00".to_owned())), "2024-05-01");
        assert_eq!((date(None), date(Some(&" ".to_owned()))), ("-".to_owned(), "-".to_owned()));
        assert_eq!((or_dash(Some("")), or_dash(Some("Unit"))), ("-".to_owned(), "Unit".to_owned()));
    }
}
