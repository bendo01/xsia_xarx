//! The classes the signed-in lecturer teaches, searchable and filtered by academic year.
//! Mirrors `web_app/src/routes/lecturer/academic/campaign/transaction/teach/index.tsx`.

use crate::controllers::AppController;
use crate::controllers::academic::lecturer::master::lecturers::LecturerProfileController;
use crate::dtos::academic::lecturer::{AssignedTeach, Lecturer, distinct_years, filter_classes};
use crate::library::i18n::{Lang, Msg};
use crate::views::components::helpers::column;
use crate::views::academic::campaign::transaction::attendance::AttendanceView;
use crate::views::academic::campaign::transaction::grade_sheet::GradeSheetView;
use crate::views::components::table::{Column, table_with_action_width};
use crate::views::components::widgets::{button, note};
use gpui::{AppContext, Context, Div, Entity, FontWeight, Subscription, Window, colors::Colors, div, prelude::*, rgb_to_hsla};
use gpui_ce_elements::editable_text::{EditableTextState, StringStorage, actions::Enter, text_input};

/// Room for the attendance and grade buttons of a row
const ACTIONS_WIDTH: f32 = 190.;

/// The screen of one class that replaces the list
enum Open {
    Grades(Entity<GradeSheetView>),
    Attendance(Entity<AttendanceView>),
}

pub struct TeachingView {
    app: Entity<AppController>,
    controller: Entity<LecturerProfileController>,
    search: Entity<EditableTextState>,
    /// The search that is applied
    query: String,
    /// `None` for every academic year
    year: Option<String>,
    /// The class being graded or marked
    open: Option<Open>,
    _subs: [Subscription; 2],
}

/// Whole numbers without decimals, others with one
fn number(value: f64) -> String {
    if value.fract() == 0.0 { format!("{value:.0}") } else { format!("{value:.1}") }
}

/// The table cells of one class
fn cells(class: &AssignedTeach, lang: Lang) -> Vec<String> {
    let code_year = [class.course_code.as_deref(), class.academic_year_name.as_deref()]
        .into_iter()
        .flatten()
        .filter(|v| !v.trim().is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    let course = [code_year.as_str(), class.course_name.as_deref().unwrap_or("-")].into_iter().filter(|v| !v.is_empty()).collect::<Vec<_>>().join("\n");
    let (held, planned) = class.sessions();
    vec![
        course,
        class.class_label().unwrap_or_else(|| "-".to_owned()),
        number(class.credits()),
        format!("{held} / {planned} ({}%)", class.progress()),
        if class.is_lecturer_home_base { Msg::Homebase.text(lang).to_owned() } else { "-".to_owned() },
    ]
}

impl TeachingView {
    pub fn new(app: Entity<AppController>, cx: &mut Context<Self>) -> Self {
        let controller = cx.new(|_| LecturerProfileController::new(app.clone()));
        let search = cx.new(|cx| EditableTextState::new(StringStorage::default(), cx));
        let subs = [cx.observe(&app, |_, _, cx| cx.notify()), cx.observe(&controller, |_, _, cx| cx.notify())];
        controller.update(cx, |c, cx| c.load(cx));
        Self { app, controller, search, query: String::new(), year: None, open: None, _subs: subs }
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        self.query = self.search.read(cx).as_str().to_string();
        cx.notify();
    }

    fn clear(&mut self, cx: &mut Context<Self>) {
        self.query.clear();
        self.year = None;
        self.search = cx.new(|cx| EditableTextState::new(StringStorage::default(), cx));
        cx.notify();
    }

    fn filters(&self, lecturer: &Lecturer, lang: Lang, colors: &Colors, cx: &mut Context<Self>) -> Div {
        let search = div()
            .flex()
            .gap_2()
            .on_action(cx.listener(|this, _: &Enter, _, cx| this.submit(cx)))
            .child(
                text_input("teaching-search")
                    .state(self.search.downgrade())
                    .placeholder(Msg::SearchClass.text(lang))
                    .placeholder_color(colors.disabled)
                    .caret_color(rgb_to_hsla(colors.text))
                    .caret_blink_interval_500ms()
                    .flex_1()
                    .min_h_auto()
                    .max_h_auto()
                    .whitespace_nowrap()
                    .px_3()
                    .py_1()
                    .rounded_lg()
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.container),
            )
            .child(button("teaching-search-submit", Msg::Search.text(lang), true, colors).on_click(cx.listener(|this, _, _, cx| this.submit(cx))))
            .when(!self.query.is_empty() || self.year.is_some(), |d| {
                d.child(button("teaching-clear", Msg::ClearFilters.text(lang), true, colors).on_click(cx.listener(|this, _, _, cx| this.clear(cx))))
            });

        let chip = |id: (&'static str, usize), label: String, year: Option<String>, selected: bool| {
            button(id, label, true, colors)
                .when(selected, |d| d.bg(colors.selected).text_color(colors.selected_text))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.year = year.clone();
                    cx.notify();
                }))
        };
        let mut years = div().flex().flex_wrap().gap_1().child(chip(("year", 0), Msg::AllAcademicYears.text(lang).to_owned(), None, self.year.is_none()));
        for (i, year) in distinct_years(&lecturer.assigned_teaches).into_iter().enumerate() {
            let label = match (&year.name, year.code) {
                (Some(name), _) => name.clone(),
                (None, Some(code)) => format!("{} {code}", Msg::AcademicYear.text(lang)),
                (None, None) => Msg::AcademicYear.text(lang).to_owned(),
            };
            let selected = self.year.as_deref() == Some(year.id.as_str());
            years = years.child(chip(("year", i + 1), label, Some(year.id), selected));
        }
        div().flex().flex_col().gap_2().child(search).child(years)
    }

    fn grade(&mut self, teach_id: String, cx: &mut Context<Self>) {
        let app = self.app.clone();
        self.open = Some(Open::Grades(cx.new(|cx| GradeSheetView::new(app, teach_id, cx))));
        cx.notify();
    }

    fn attendance(&mut self, teach_id: String, cx: &mut Context<Self>) {
        let app = self.app.clone();
        self.open = Some(Open::Attendance(cx.new(|cx| AttendanceView::new(app, teach_id, cx))));
        cx.notify();
    }

    fn back(&mut self, cx: &mut Context<Self>) {
        self.open = None;
        // the sessions and grades may have changed
        self.controller.update(cx, |c, cx| c.load(cx));
        cx.notify();
    }

    fn classes(&self, lecturer: &Lecturer, lang: Lang, colors: &Colors, cx: &mut Context<Self>) -> Div {
        let found = filter_classes(&lecturer.assigned_teaches, &self.query, self.year.as_deref());
        if found.is_empty() {
            return div().child(note(Msg::NoTeachingClasses.text(lang), colors));
        }
        let columns: [Column; 5] = [
            column(Msg::CourseCodeName, lang, None),
            column(Msg::ClassSection, lang, Some(110.)),
            column(Msg::Credits, lang, Some(60.)),
            column(Msg::TeachingSessions, lang, Some(150.)),
            column(Msg::Homebase, lang, Some(100.)),
        ];
        let credits: f64 = found.iter().map(|c| c.credits()).sum::<f64>() + 0.0;
        let summary = format!("{}: {} · {}: {}", Msg::AssignedClasses.text(lang), found.len(), Msg::Credits.text(lang), number(credits));
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(note(summary, colors))
            .child(table_with_action_width(
                &columns,
                found
                    .into_iter()
                    .enumerate()
                    .map(|(i, class)| {
                        let (grade_id, attend_id) = (class.teach_id.clone(), class.teach_id.clone());
                        let action = div()
                            .flex()
                            .gap_1()
                            .child(
                                button(("attend-class", i), Msg::Attendance.text(lang), true, colors)
                                    .on_click(cx.listener(move |this, _, _, cx| this.attendance(attend_id.clone(), cx))),
                            )
                            .child(
                                button(("grade-class", i), Msg::Grades.text(lang), true, colors)
                                    .on_click(cx.listener(move |this, _, _, cx| this.grade(grade_id.clone(), cx))),
                            )
                            .into_any_element();
                        (cells(class, lang), Some(action))
                    })
                    .collect(),
                ACTIONS_WIDTH,
                colors,
            ))
    }
}

impl Render for TeachingView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = Colors::for_appearance(window);
        let lang = self.app.read(cx).lang;
        let state = self.controller.read(cx).state.clone();
        let panel = div().id("teaching-panel").size_full().overflow_y_scroll().flex().flex_col().gap_4();
        if let Some(open) = &self.open {
            let back = button("class-back", Msg::BackToClasses.text(lang), true, &colors).on_click(cx.listener(|this, _, _, cx| this.back(cx)));
            let screen = match open {
                Open::Grades(view) => div().flex_1().min_h_0().child(view.clone()),
                Open::Attendance(view) => div().flex_1().min_h_0().child(view.clone()),
            };
            return panel.child(div().flex().child(back)).child(screen);
        }

        if state.loading {
            return panel.child(note(Msg::Loading.text(lang), &colors));
        }
        if let Some(error) = state.error {
            return panel.child(div().text_sm().text_color(gpui::red()).child(error.text(lang))).child(
                button("teaching-retry", Msg::Retry.text(lang), true, &colors)
                    .on_click(cx.listener(|this, _, _, cx| this.controller.update(cx, |c, cx| c.load(cx)))),
            );
        }
        let Some(lecturer) = state.lecturer else {
            return panel.child(note(Msg::NoLecturer.text(lang), &colors));
        };
        let name = state.individual.as_ref().map(|p| p.full_name()).or_else(|| lecturer.name.clone()).unwrap_or_default();
        let heading = div()
            .flex()
            .flex_col()
            .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).child(Msg::AssignedTeachingClasses.text(lang)))
            .child(note(format!("{}: {} · {name}", Msg::Nidn.text(lang), lecturer.code), &colors));
        panel.child(heading).child(self.filters(&lecturer, lang, &colors, cx)).child(self.classes(&lecturer, lang, &colors, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_class_reads_as_one_row() {
        let class: AssignedTeach = serde_json::from_str(
            r#"{"teach_id":"t1","course_code":"TIF101","course_name":"Basis Data","class_name":"A","academic_year_name":"2024 / 1",
                "credit":0.0,"course_total_credit":3.0,"planning":16,"realization":4,"is_lecturer_home_base":true}"#,
        )
        .unwrap();
        assert_eq!(cells(&class, Lang::Id), ["TIF101 · 2024 / 1\nBasis Data", "A", "3", "4 / 16 (25%)", "Homebase"]);
        let bare: AssignedTeach = serde_json::from_str(r#"{"teach_id":"t2"}"#).unwrap();
        assert_eq!(cells(&bare, Lang::En), ["-", "-", "0", "0 / 16 (0%)", "-"]);
    }
}
