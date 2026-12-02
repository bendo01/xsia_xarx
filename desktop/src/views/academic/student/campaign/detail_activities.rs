//! Adding and dropping the courses of one semester.

use crate::controllers::AppController;
use crate::controllers::academic::student::campaign::detail_activities::{EnrollmentController, EnrollmentState, Plan};
use crate::library::i18n::{Lang, Msg};
use crate::dtos::academic::student::block_message;
use crate::views::components::helpers::{column, dash};
use crate::views::components::table::{Column, table_with_actions};
use crate::views::components::widgets::{button, note};
use gpui::{AnyElement, AppContext, Context, Div, Entity, FontWeight, Subscription, Window, colors::Colors, div, prelude::*};

pub struct EnrollmentView {
    app: Entity<AppController>,
    controller: Entity<EnrollmentController>,
    _subs: [Subscription; 2],
}

/// Lines of a cell, or a dash
fn lines(values: &[String]) -> String {
    if values.is_empty() { "-".to_owned() } else { values.join("\n") }
}

impl EnrollmentView {
    pub fn new(app: Entity<AppController>, activity_id: String, cx: &mut Context<Self>) -> Self {
        let controller = cx.new(|_| EnrollmentController::new(app.clone(), activity_id));
        let subs = [cx.observe(&app, |_, _, cx| cx.notify()), cx.observe(&controller, |_, _, cx| cx.notify())];
        controller.update(cx, |c, cx| c.load(cx));
        Self { app, controller, _subs: subs }
    }

    fn taken(&self, plan: &Plan, state: &EnrollmentState, lang: Lang, colors: &Colors, cx: &mut Context<Self>) -> Div {
        let columns: [Column; 4] = [
            column(Msg::CourseCode, lang, Some(100.)),
            column(Msg::CourseTitle, lang, None),
            column(Msg::Credits, lang, Some(60.)),
            column(Msg::Grade, lang, Some(80.)),
        ];
        let allowed = !state.busy && !plan.offerings.locked;
        let rows = plan
            .taken
            .iter()
            .enumerate()
            .map(|(i, course)| {
                let confirming = state.pending_drop.as_deref() == Some(course.id.as_str());
                let label = if confirming { Msg::ConfirmDrop } else { Msg::Drop };
                let id = course.id.clone();
                let action = button(("drop", i), label.text(lang), allowed, colors)
                    .when(confirming, |d| d.text_color(gpui::red()))
                    .when(allowed, |d| d.on_click(cx.listener(move |this, _, _, cx| this.controller.update(cx, |c, cx| c.drop_course(&id, cx)))))
                    .into_any_element();
                let cells = vec![course.code().to_owned(), course.title().to_owned(), format!("{:.0}", course.credits()), course.grade_letter().to_owned()];
                (cells, Some(action))
            })
            .collect::<Vec<_>>();
        section(Msg::TakenCourses, Msg::NoCourses, &columns, rows, lang, colors)
    }

    fn available(&self, plan: &Plan, state: &EnrollmentState, lang: Lang, colors: &Colors, cx: &mut Context<Self>) -> Div {
        let columns: [Column; 7] = [
            column(Msg::CourseCode, lang, Some(100.)),
            column(Msg::CourseTitle, lang, None),
            column(Msg::Credits, lang, Some(50.)),
            column(Msg::Class, lang, Some(60.)),
            column(Msg::Lecturer, lang, Some(200.)),
            column(Msg::Schedule, lang, Some(180.)),
            column(Msg::Seats, lang, Some(70.)),
        ];
        let rows = plan
            .offerings
            .offerings
            .iter()
            .enumerate()
            .map(|(i, offering)| {
                let action = match &offering.block {
                    Some(code) => note(block_message(code).text(lang), colors).into_any_element(),
                    None => {
                        let offering = offering.clone();
                        button(("take", i), Msg::Take.text(lang), !state.busy, colors)
                            .when(!state.busy, |d| {
                                d.on_click(cx.listener(move |this, _, _, cx| this.controller.update(cx, |c, cx| c.take(&offering, cx))))
                            })
                            .into_any_element()
                    }
                };
                let cells = vec![
                    offering.course_code.clone(),
                    offering.course_name.clone(),
                    format!("{:.0}", offering.credits),
                    dash(offering.class_name.as_ref()),
                    lines(&offering.lecturers),
                    lines(&offering.schedules),
                    offering.seats(),
                ];
                (cells, Some(action))
            })
            .collect::<Vec<_>>();
        section(Msg::AvailableClasses, Msg::NoClasses, &columns, rows, lang, colors)
    }
}

fn section(title: Msg, empty: Msg, columns: &[Column], rows: Vec<(Vec<String>, Option<AnyElement>)>, lang: Lang, colors: &Colors) -> Div {
    let body = if rows.is_empty() { note(empty.text(lang), colors) } else { table_with_actions(columns, rows, colors) };
    div().flex().flex_col().gap_1().child(div().font_weight(FontWeight::SEMIBOLD).child(title.text(lang))).child(body)
}

impl Render for EnrollmentView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = Colors::for_appearance(window);
        let lang = self.app.read(cx).lang;
        let state = self.controller.read(cx).state.clone();

        let can_refresh = !state.busy && !state.loading;
        let refresh = button("refresh-enrollment", Msg::Refresh.text(lang), can_refresh, &colors)
            .when(can_refresh, |d| d.on_click(cx.listener(|this, _, _, cx| this.controller.update(cx, |c, cx| c.load(cx)))));
        let credits = state.plan.as_ref().map(|p| {
            format!("{}: {:.0} / {:.0}", Msg::Credits.text(lang), p.offerings.credits_taken, p.offerings.max_credits)
        });
        let locked = state.plan.as_ref().is_some_and(|p| p.offerings.locked);
        let live = state.plan.is_some().then(|| {
            let label = if state.live { Msg::Live } else { Msg::Offline };
            let dot = div().size_2().rounded_full();
            let dot = if state.live { dot.bg(gpui::green()) } else { dot.bg(colors.disabled) };
            div()
                .flex()
                .items_center()
                .gap_1()
                .text_xs()
                .text_color(colors.disabled)
                .child(dot)
                .child(label.text(lang))
        });

        let mut body = div().id("enrollment-body").flex_1().min_h_0().overflow_y_scroll().flex().flex_col().gap_4();
        if state.loading {
            body = body.child(note(Msg::Loading.text(lang), &colors));
        }
        if let Some(error) = &state.load_error {
            body = body.child(div().text_sm().text_color(gpui::red()).child(error.text(lang)));
        }
        if let Some(plan) = &state.plan {
            body = body.child(self.taken(plan, &state, lang, &colors, cx)).child(self.available(plan, &state, lang, &colors, cx));
        }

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
                    .child(div().flex_1().children(credits))
                    .when(locked, |d| d.child(note(Msg::SemesterLocked.text(lang), &colors)))
                    .children(live)
                    .child(refresh),
            )
            .children(state.failure_text(lang).map(|text| div().text_sm().text_color(gpui::red()).child(text)))
            .child(body)
    }
}
