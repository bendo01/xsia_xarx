//! Attendance of one class: pick a meeting, mark each student, save, and show the rotating QR code students scan.
//! Marks made elsewhere (a QR scan, another device) appear as they happen. Mirrors
//! `web_app/src/routes/lecturer/academic/campaign/transaction/teach/[id]/attendance.tsx`; the server decides what is stored.

use crate::controllers::AppController;
use crate::controllers::academic::campaign::transaction::attendance::{AttendanceController, AttendanceState, print_endpoint};
use crate::controllers::academic::student::campaign::student_activities::{PrintController, PrintState};
use crate::library::files;
use crate::dtos::academic::campaign::transaction::attendance::{AttendType, Meeting, QrToken, Roster, qr_modules};
use crate::library::i18n::{Lang, Msg};
use crate::views::components::widgets::{button, note};
use gpui::{AppContext, Context, Div, Entity, FontWeight, Subscription, Window, colors::Colors, div, prelude::*, px, rgb_to_hsla};

const CODE_WIDTH: f32 = 110.;
const METHOD_WIDTH: f32 = 90.;
/// The QR code is drawn inside this many pixels
const QR_SIZE: f32 = 240.;

/// Text of a meeting button: its number, and UTS / UAS where it is an exam, and a mark while its QR is open
fn meeting_label(meeting: &Meeting, lang: Lang) -> String {
    let exam = match meeting.meeting_type.as_str() {
        "midterm" => Some(Msg::MidtermShort),
        "final" => Some(Msg::FinalExamShort),
        _ => None,
    };
    let mut label = meeting.sequence.to_string();
    if let Some(exam) = exam {
        label = format!("{label} · {}", exam.text(lang));
    }
    if meeting.is_qr_open {
        label.push_str(" · QR");
    }
    label
}

/// How a mark was made
fn method_text(method: Option<&str>, lang: Lang) -> &'static str {
    match method {
        Some("qr") => Msg::MethodQr.text(lang),
        Some("manual") => Msg::MethodManual.text(lang),
        _ => "-",
    }
}

pub struct AttendanceView {
    app: Entity<AppController>,
    controller: Entity<AttendanceController>,
    print: Entity<PrintController>,
    teach_id: String,
    _subs: [Subscription; 3],
}

impl AttendanceView {
    pub fn new(app: Entity<AppController>, teach_id: String, cx: &mut Context<Self>) -> Self {
        let controller = cx.new(|_| AttendanceController::new(app.clone(), teach_id.clone()));
        let print = cx.new(|_| PrintController::new(app.clone()));
        let subs = [
            cx.observe(&app, |_, _, cx| cx.notify()),
            cx.observe(&controller, |_, _, cx| cx.notify()),
            cx.observe(&print, |_, _, cx| cx.notify()),
        ];
        controller.update(cx, |c, cx| c.load(cx));
        Self { app, controller, print, teach_id, _subs: subs }
    }

    fn meetings(&self, state: &AttendanceState, lang: Lang, colors: &Colors, cx: &mut Context<Self>) -> Div {
        let live = div().text_sm().text_color(if state.live { gpui::green() } else { rgb_to_hsla(colors.disabled) }).child(if state.live {
            format!("● {}", Msg::Live.text(lang))
        } else {
            format!("○ {}", Msg::Offline.text(lang))
        });
        let buttons = state.meetings.iter().enumerate().map(|(i, meeting)| {
            let id = meeting.id.clone();
            let selected = state.active.as_deref() == Some(meeting.id.as_str());
            let enabled = !state.busy;
            button(("meeting", i), meeting_label(meeting, lang), enabled, colors)
                .when(selected, |d| d.bg(colors.selected).text_color(colors.selected_text))
                .when(enabled, |d| d.on_click(cx.listener(move |this, _, _, cx| this.controller.update(cx, |c, cx| c.select(id.clone(), cx)))))
        });
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().flex().items_center().gap_3().child(div().text_lg().font_weight(FontWeight::SEMIBOLD).child(Msg::Attendance.text(lang))).child(live))
            .child(div().flex().flex_wrap().gap_1().children(buttons))
    }

    fn actions(&self, state: &AttendanceState, roster: &Roster, lang: Lang, colors: &Colors, cx: &mut Context<Self>) -> Div {
        let unsaved = state.unsaved();
        let editable = !state.locked;
        let can_save = editable && !state.busy && !unsaved.is_empty();
        let can_mark_all = editable && !state.busy && roster.present_type().is_some() && !roster.entries.is_empty();
        let qr_open = state.active_meeting().is_some_and(|m| m.is_qr_open);

        let mark_all = button("attendance-all", Msg::MarkAllPresent.text(lang), can_mark_all, colors)
            .when(can_mark_all, |d| d.on_click(cx.listener(|this, _, _, cx| this.controller.update(cx, |c, cx| c.mark_all_present(cx)))));
        let save = button("attendance-save", Msg::SaveAttendance.text(lang), can_save, colors)
            .when(can_save, |d| d.on_click(cx.listener(|this, _, _, cx| this.controller.update(cx, |c, cx| c.save(cx)))));

        let can_qr = !state.busy && state.active.is_some();
        let qr = if state.active_qr().is_some() {
            button("attendance-qr-close", Msg::CloseQr.text(lang), can_qr, colors)
                .when(can_qr, |d| d.on_click(cx.listener(|this, _, _, cx| this.controller.update(cx, |c, cx| c.close_qr(cx)))))
        } else if qr_open {
            button("attendance-qr-show", Msg::ShowQr.text(lang), can_qr, colors)
                .when(can_qr, |d| d.on_click(cx.listener(|this, _, _, cx| this.controller.update(cx, |c, cx| c.show_qr(cx)))))
        } else {
            let can_open = can_qr && editable;
            button("attendance-qr-open", Msg::OpenQr.text(lang), can_open, colors)
                .when(can_open, |d| d.on_click(cx.listener(|this, _, _, cx| this.controller.update(cx, |c, cx| c.open_qr(cx)))))
        };

        let mut notes = Vec::new();
        if state.locked {
            notes.push(Msg::AttendanceLocked.text(lang).to_owned());
        }
        if !unsaved.is_empty() {
            notes.push(Msg::UnsavedAttendance.text(lang).to_owned());
        } else if let Some(saved) = state.saved {
            notes.push(format!("{saved} {}", Msg::SavedEntries.text(lang)));
        }
        if qr_open && state.active_qr().is_none() {
            notes.push(Msg::QrOpenElsewhere.text(lang).to_owned());
        }
        div()
            .flex()
            .items_center()
            .gap_3()
            .child(div().flex_1().flex().flex_col().children(notes.into_iter().map(|n| note(n, colors))))
            .child(qr)
            .when(editable, |d| d.child(mark_all).child(save))
    }

    /// The two attendance sheets as PDF (blank to fill by hand, or as marked now) and how the last download went
    fn sheets(&self, lang: Lang, colors: &Colors, cx: &mut Context<Self>) -> Div {
        let state = self.print.read(cx).state.clone();
        let idle = !matches!(state, PrintState::Working);
        let mut row = div().flex().items_center().gap_2();
        for (id, filled, label) in [("print-blank", false, Msg::PrintBlankSheet), ("print-filled", true, Msg::PrintFilledSheet)] {
            let (print, endpoint) = (self.print.clone(), print_endpoint(&self.teach_id, filled));
            let name = files::pdf_name(Msg::Attendance.text(Lang::En), &format!("{}_{}", &self.teach_id[..self.teach_id.len().min(8)], if filled { "filled" } else { "blank" }));
            row = row.child(
                button(id, label.text(lang), idle, colors)
                    .when(idle, |d| d.on_click(move |_, _, cx| print.update(cx, |p, cx| p.download(endpoint.clone(), name.clone(), cx)))),
            );
        }
        let status = match state {
            PrintState::Idle => None,
            PrintState::Working => Some(note(Msg::PreparingDocument.text(lang), colors)),
            PrintState::Saved(path) => Some(note(format!("{} {}", Msg::SavedTo.text(lang), path.display()), colors)),
            PrintState::Failed(error) => Some(div().text_sm().text_color(gpui::red()).child(error.text(lang))),
        };
        div().flex().flex_col().gap_1().child(row).children(status)
    }

    /// The QR code of the current token, drawn module by module on a white square
    fn qr(&self, token: &QrToken, lang: Lang, colors: &Colors) -> Div {
        let Some(modules) = qr_modules(&token.token) else { return div() };
        // the quiet zone is the white padding around the modules
        let cell = (QR_SIZE / modules.len() as f32).floor().max(1.0);
        let rows = modules.into_iter().map(|row| {
            div().flex().children(row.into_iter().map(|dark| div().size(px(cell)).flex_none().bg(if dark { gpui::black() } else { gpui::white() })))
        });
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap_1()
            .child(div().p_3().bg(gpui::white()).child(div().flex().flex_col().children(rows)))
            .child(note(Msg::QrHint.text(lang), colors))
    }

    fn roster(&self, state: &AttendanceState, roster: &Roster, lang: Lang, colors: &Colors, cx: &mut Context<Self>) -> Div {
        let line = || div().flex().items_center().gap_2().py_1().border_b_1().border_color(colors.border).text_sm();
        let header = line()
            .font_weight(FontWeight::SEMIBOLD)
            .child(div().w(px(CODE_WIDTH)).flex_none().child(Msg::StudentNumber.text(lang)))
            .child(div().flex_1().min_w_0().child(Msg::FullName.text(lang)))
            .child(div().child(Msg::Status.text(lang)))
            .child(div().w(px(METHOD_WIDTH)).flex_none().child(Msg::Method.text(lang)));
        let editable = !state.locked && !state.busy;
        let rows = roster.entries.iter().enumerate().map(|(i, entry)| {
            let chosen = state.edits.get(&entry.student_id).or(entry.attend_type_id.as_ref());
            let marks = roster.attend_types.iter().enumerate().map(|(j, kind): (usize, &AttendType)| {
                let selected = chosen == Some(&kind.id);
                let (student, kind_id) = (entry.student_id.clone(), kind.id.clone());
                button(("mark", i * 1000 + j), kind.label().to_owned(), editable, colors)
                    .when(selected, |d| d.bg(colors.selected).text_color(colors.selected_text))
                    .when(editable, |d| d.on_click(cx.listener(move |this, _, _, cx| this.controller.update(cx, |c, cx| c.set_mark(&student, &kind_id, cx)))))
            });
            line()
                .child(div().w(px(CODE_WIDTH)).flex_none().child(entry.student_code.clone()))
                .child(div().flex_1().min_w_0().child(entry.student_name.clone()))
                .child(div().flex().gap_1().children(marks))
                .child(div().w(px(METHOD_WIDTH)).flex_none().child(method_text(entry.method.as_deref().filter(|_| !state.edits.contains_key(&entry.student_id)), lang)))
        });
        div().flex().flex_col().child(header).children(rows)
    }
}

impl Render for AttendanceView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = Colors::for_appearance(window);
        let lang = self.app.read(cx).lang;
        let state = self.controller.read(cx).state.clone();
        let panel = div().id("attendance").size_full().overflow_y_scroll().flex().flex_col().gap_3();

        let failure = state.failure_text(lang).map(|t| div().text_sm().text_color(gpui::red()).child(t));
        if state.meetings.is_empty() {
            let panel = panel.children(failure);
            return if state.loading {
                panel.child(note(Msg::Loading.text(lang), &colors))
            } else {
                panel.child(note(Msg::NoMeetings.text(lang), &colors)).child(
                    button("attendance-retry", Msg::Retry.text(lang), !state.busy, &colors)
                        .on_click(cx.listener(|this, _, _, cx| this.controller.update(cx, |c, cx| c.load(cx)))),
                )
            };
        }
        let panel = panel.child(self.meetings(&state, lang, &colors, cx)).child(self.sheets(lang, &colors, cx)).children(failure);
        let Some(roster) = state.roster.clone() else {
            return panel.child(note(Msg::Loading.text(lang), &colors));
        };
        let panel = panel.child(self.actions(&state, &roster, lang, &colors, cx));
        let panel = match state.active_qr() {
            Some(token) => panel.child(self.qr(token, lang, &colors)),
            None => panel,
        };
        if roster.entries.is_empty() {
            return panel.child(note(Msg::NoStudentsInMeeting.text(lang), &colors));
        }
        panel.child(self.roster(&state, &roster, lang, &colors, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_meeting_button_shows_exams_and_open_qr() {
        let meeting = |sequence, kind: &str, open| Meeting { id: "m".into(), sequence, meeting_type: kind.into(), is_qr_open: open };
        assert_eq!(meeting_label(&meeting(3, "regular", false), Lang::Id), "3");
        assert_eq!(meeting_label(&meeting(8, "midterm", false), Lang::Id), "8 · UTS");
        assert_eq!(meeting_label(&meeting(16, "final", true), Lang::En), "16 · Final · QR");
    }

    #[test]
    fn a_method_reads_as_text() {
        assert_eq!(method_text(Some("qr"), Lang::Id), "QR");
        assert_eq!(method_text(Some("manual"), Lang::En), "Manual");
        assert_eq!(method_text(None, Lang::En), "-");
    }
}
