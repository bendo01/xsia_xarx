use crate::controllers::academic::student::master::students::StudentController;
use crate::library::i18n::{Lang, Msg};
use crate::dtos::academic::student::{SemesterActivity, Student};
use crate::views::components::table::{Column, table};
use crate::views::components::widgets::{button, note};
use gpui::{App, Div, Entity, FontWeight, colors::Colors, div, prelude::*};

/// The student's semesters, or why there is nothing to show.
pub fn student_panel(controller: &Entity<StudentController>, lang: Lang, colors: &Colors, cx: &App) -> impl IntoElement {
    let state = controller.read(cx).state.clone();
    let panel = div().id("student-panel").size_full().overflow_y_scroll().flex().flex_col().items_start().gap_3();

    if state.loading {
        return panel.child(note(Msg::Loading.text(lang), colors));
    }
    if let Some(error) = state.error {
        let controller = controller.clone();
        return panel.child(div().text_sm().text_color(gpui::red()).child(error.text(lang))).child(
            button("student-retry", Msg::Retry.text(lang), true, colors).on_click(move |_, _, cx| controller.update(cx, |c, cx| c.load(cx))),
        );
    }
    let Some(student) = state.student else {
        return panel.child(note(Msg::NoStudent.text(lang), colors));
    };
    let panel = panel.child(heading(&student, colors));
    if state.activities.is_empty() {
        return panel.child(note(Msg::NoActivity.text(lang), colors));
    }
    let title = |msg: Msg| msg.text(lang).into();
    let columns: [Column; 6] = [
        (title(Msg::Semester), None),
        (title(Msg::Status), Some(160.)),
        (title(Msg::Credits), Some(70.)),
        (title(Msg::SemesterGpa), Some(70.)),
        (title(Msg::TotalCredits), Some(110.)),
        (title(Msg::CumulativeGpa), Some(70.)),
    ];
    panel.child(table(&columns, state.activities.iter().map(cells).collect(), colors).w_full())
}

fn heading(student: &Student, colors: &Colors) -> Div {
    let details: Vec<&str> = [Some(student.code.as_str()), student.unit_name.as_deref(), student.status_name.as_deref()]
        .into_iter()
        .flatten()
        .collect();
    div()
        .flex()
        .flex_col()
        .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).child(student.name.clone()))
        .child(note(details.join(" · "), colors))
}

fn cells(a: &SemesterActivity) -> Vec<String> {
    let credits = |v: Option<f64>| v.map_or_else(|| "-".to_owned(), |v| format!("{v:.0}"));
    vec![
        a.title().to_owned(),
        a.status_name.clone().unwrap_or_else(|| "-".to_owned()),
        credits(a.total_credit),
        format!("{:.2}", a.cumulative_index),
        credits(a.grand_total_credit),
        format!("{:.2}", a.grand_cumulative_index),
    ]
}
