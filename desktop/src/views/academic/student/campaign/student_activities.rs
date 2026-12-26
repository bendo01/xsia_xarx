//! The student's semesters and, for a chosen one, its courses.

use crate::controllers::academic::student::campaign::student_activities::{self as data, Document, PrintController, PrintState};
use crate::controllers::AppController;
use crate::library::i18n::{Lang, Msg};
use crate::dtos::academic::student::{CourseRow, SemesterActivity, total_credits};
use crate::views::academic::student::campaign::detail_activities::EnrollmentView;
use crate::views::components::list_screen::{ListLayout, ListScreen, Opened};
use crate::views::components::helpers::{column, dash, who};
use crate::views::components::widgets::{button, note};
use gpui::{AnyView, AppContext, Context, Div, Entity, FontWeight, Subscription, Window, colors::Colors, div, prelude::*};

pub fn institution_activities<V: 'static>(app: &Entity<AppController>, cx: &mut Context<V>) -> AnyView {
    let (_, staff_id) = who(app, cx);
    let layout = ListLayout {
        columns: |lang| {
            vec![
                column(Msg::StudentNumber, lang, Some(130.)),
                column(Msg::Student, lang, None),
                column(Msg::Semester, lang, Some(180.)),
                column(Msg::Credits, lang, Some(60.)),
                column(Msg::SemesterGpa, lang, Some(60.)),
                column(Msg::CumulativeGpa, lang, Some(60.)),
                column(Msg::Status, lang, Some(110.)),
                column(Msg::LockStatus, lang, Some(90.)),
            ]
        },
        cells: |_, a: &SemesterActivity, lang| {
            vec![
                dash(a.student_code.as_ref()),
                dash(a.student_name.as_ref()),
                a.title().to_owned(),
                credits(a.total_credit),
                format!("{:.2}", a.cumulative_index),
                format!("{:.2}", a.cumulative_gpa()),
                dash(a.status_name.as_ref()),
                if a.is_lock.unwrap_or(false) { Msg::Locked } else { Msg::Unlocked }.text(lang).to_owned(),
            ]
        },
        search: Some(Msg::SearchStudent),
        open: None,
        empty: Msg::NoActivity,
    };
    cx.new(|cx| ListScreen::new(app.clone(), layout, data::institution_activities(staff_id), cx)).into()
}

struct Detail {
    semester: SemesterActivity,
    courses: Entity<ListScreen<CourseRow>>,
    /// Dropped with the detail, which cancels a download in progress
    print: Entity<PrintController>,
    /// Open while courses are being added or dropped
    enrollment: Option<Entity<EnrollmentView>>,
    _subs: [Subscription; 2],
}

pub struct ActivitiesView {
    app: Entity<AppController>,
    /// Kept while a detail is open, so going back returns to the same page
    semesters: Entity<ListScreen<SemesterActivity>>,
    detail: Option<Detail>,
    _subs: [Subscription; 2],
}

fn credits(value: Option<f64>) -> String {
    value.map_or_else(|| "-".to_owned(), |v| format!("{v:.0}"))
}

fn semester_layout() -> ListLayout<SemesterActivity> {
    ListLayout {
        columns: |lang| {
            vec![
                column(Msg::Semester, lang, None),
                column(Msg::Status, lang, Some(150.)),
                column(Msg::Credits, lang, Some(70.)),
                column(Msg::SemesterGpa, lang, Some(70.)),
                column(Msg::CumulativeGpa, lang, Some(70.)),
            ]
        },
        cells: |_, a, _| {
            vec![
                a.title().to_owned(),
                dash(a.status_name.as_ref()),
                credits(a.total_credit),
                format!("{:.2}", a.cumulative_index),
                format!("{:.2}", a.grand_cumulative_index),
            ]
        },
        search: None,
        open: Some(Msg::Detail),
        empty: Msg::NoActivity,
    }
}

fn course_layout() -> ListLayout<CourseRow> {
    ListLayout {
        columns: |lang| {
            vec![
                column(Msg::Number, lang, Some(36.)),
                column(Msg::CourseCode, lang, Some(100.)),
                column(Msg::CourseTitle, lang, None),
                column(Msg::Credits, lang, Some(50.)),
                column(Msg::Lecturer, lang, Some(220.)),
                column(Msg::Mark, lang, Some(90.)),
                column(Msg::Grade, lang, Some(80.)),
                column(Msg::Point, lang, Some(60.)),
                column(Msg::LockStatus, lang, Some(90.)),
            ]
        },
        cells: |i, c, lang| {
            let lecturers = c.lecturers();
            vec![
                (i + 1).to_string(),
                c.code().to_owned(),
                c.title().to_owned(),
                format!("{:.0}", c.credits()),
                if lecturers.is_empty() { "-".to_owned() } else { lecturers.join("\n") },
                c.mark.map_or_else(|| "-".to_owned(), |m| format!("{m:.1}")),
                c.grade_letter().to_owned(),
                c.grade_point().map_or_else(|| "-".to_owned(), |p| format!("{p:.2}")),
                if c.is_lock.unwrap_or(false) { Msg::Locked } else { Msg::Unlocked }.text(lang).to_owned(),
            ]
        },
        search: None,
        open: None,
        empty: Msg::NoCourses,
    }
}

impl ActivitiesView {
    pub fn new(app: Entity<AppController>, cx: &mut Context<Self>) -> Self {
        let (individual_id, roleable_id) = who(&app, cx);
        let semesters = cx.new(|cx| ListScreen::new(app.clone(), semester_layout(), data::activities(individual_id, roleable_id), cx));
        let subs = [
            cx.observe(&app, |_, _, cx| cx.notify()),
            cx.subscribe(&semesters, |this, _, opened: &Opened<SemesterActivity>, cx| this.open(opened.0.clone(), cx)),
        ];
        Self { app, semesters, detail: None, _subs: subs }
    }

    fn open(&mut self, semester: SemesterActivity, cx: &mut Context<Self>) {
        let app = self.app.clone();
        let print = cx.new(|_| PrintController::new(app.clone()));
        let courses = cx.new(|cx| ListScreen::new(app, course_layout(), crate::controllers::academic::student::campaign::detail_activities::courses(semester.id.clone()), cx));
        let list = courses.read(cx).list().clone();
        // the summary above the table follows the loaded courses
        let subs = [cx.observe(&list, |_, _, cx| cx.notify()), cx.observe(&print, |_, _, cx| cx.notify())];
        self.detail = Some(Detail { semester, courses, print, enrollment: None, _subs: subs });
        cx.notify();
    }

    fn start_enrollment(&mut self, cx: &mut Context<Self>) {
        let app = self.app.clone();
        if let Some(detail) = &mut self.detail {
            let activity_id = detail.semester.id.clone();
            detail.enrollment = Some(cx.new(|cx| EnrollmentView::new(app, activity_id, cx)));
            cx.notify();
        }
    }

    /// Back to the semester: its courses and the semester list may have changed.
    fn end_enrollment(&mut self, cx: &mut Context<Self>) {
        if let Some(detail) = &mut self.detail {
            detail.enrollment = None;
            let courses = detail.courses.read(cx).list().clone();
            let semesters = self.semesters.read(cx).list().clone();
            courses.update(cx, |l, cx| l.reload(cx));
            semesters.update(cx, |l, cx| l.reload(cx));
            cx.notify();
        }
    }

    /// The two print buttons and, below them, how the last one went.
    fn documents(detail: &Detail, lang: Lang, colors: &Colors, cx: &mut Context<Self>) -> (Div, Option<Div>) {
        let state = detail.print.read(cx).state.clone();
        let idle = !matches!(state, PrintState::Working);
        let mut buttons = div().flex().gap_2();
        for (id, document, label) in [("print-krs", Document::StudyPlan, Msg::PrintKrs), ("print-khs", Document::StudyResult, Msg::PrintKhs)] {
            let (print, activity_id, title) = (detail.print.clone(), detail.semester.id.clone(), detail.semester.title().to_owned());
            buttons = buttons.child(button(id, label.text(lang), idle, colors).when(idle, |d| {
                d.on_click(move |_, _, cx| print.update(cx, |p, cx| p.print(document, activity_id.clone(), &title, cx)))
            }));
        }
        let status = match state {
            PrintState::Idle => None,
            PrintState::Working => Some(note(Msg::PreparingDocument.text(lang), colors)),
            PrintState::Saved(path) => Some(note(format!("{} {}", Msg::SavedTo.text(lang), path.display()), colors)),
            PrintState::Failed(error) => Some(div().text_sm().text_color(gpui::red()).child(error.text(lang))),
        };
        (buttons, status)
    }

    fn summary(detail: &Detail, lang: Lang, colors: &Colors, cx: &Context<Self>) -> Div {
        let state = &detail.courses.read(cx).list().read(cx).state;
        let loaded = !state.loading && state.error.is_none();
        let known = |value: String| if loaded { value } else { "-".to_owned() };
        let stat = |label: Msg, value: String| {
            div()
                .flex()
                .flex_col()
                .px_4()
                .py_2()
                .rounded_lg()
                .border_1()
                .border_color(colors.border)
                .child(note(label.text(lang), colors))
                .child(div().text_xl().font_weight(FontWeight::SEMIBOLD).child(value))
        };
        div()
            .flex()
            .flex_wrap()
            .gap_3()
            .child(stat(Msg::CourseCount, known(state.items.len().to_string())))
            .child(stat(Msg::CreditsTaken, known(format!("{:.0}", total_credits(&state.items)))))
            .child(stat(Msg::SemesterGpaLong, format!("{:.2}", detail.semester.cumulative_index)))
            .child(stat(Msg::CumulativeGpaLong, format!("{:.2}", detail.semester.cumulative_gpa())))
    }
}

impl Render for ActivitiesView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = Colors::for_appearance(window);
        let lang = self.app.read(cx).lang;
        let Some(detail) = &self.detail else {
            return div().size_full().child(self.semesters.clone());
        };
        if let Some(enrollment) = &detail.enrollment {
            let title = format!("{} · {}", Msg::AddCourses.text(lang), detail.semester.title());
            let enrollment = enrollment.clone();
            let back = button("back-to-semester", Msg::BackToSemester.text(lang), true, &colors)
                .on_click(cx.listener(|this, _, _, cx| this.end_enrollment(cx)));
            return div()
                .size_full()
                .flex()
                .flex_col()
                .gap_3()
                .child(div().flex().items_center().gap_3().child(back).child(div().text_lg().font_weight(FontWeight::SEMIBOLD).child(title)))
                .child(div().flex_1().min_h_0().child(enrollment));
        }
        let can_enroll = !detail.semester.is_lock.unwrap_or(false);
        let add = button("add-courses", Msg::AddCourses.text(lang), can_enroll, &colors)
            .when(can_enroll, |d| d.on_click(cx.listener(|this, _, _, cx| this.start_enrollment(cx))));
        let summary = Self::summary(detail, lang, &colors, cx);
        let (buttons, status) = Self::documents(detail, lang, &colors, cx);
        let (title, courses) = (detail.semester.title().to_owned(), detail.courses.clone());
        let back = button("back-to-activities", Msg::BackToActivities.text(lang), true, &colors).on_click(cx.listener(|this, _, _, cx| {
            this.detail = None;
            cx.notify();
        }));

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(back)
                    .child(div().flex_1().min_w_0().text_lg().font_weight(FontWeight::SEMIBOLD).child(title))
                    .child(add)
                    .child(buttons),
            )
            .children(status)
            .child(summary)
            .child(div().flex_1().min_h_0().child(courses))
    }
}
