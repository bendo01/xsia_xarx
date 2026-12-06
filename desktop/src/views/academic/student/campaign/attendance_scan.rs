//! Attendance by QR for a student: paste the code the lecturer shows and send it. The desktop has no camera scanner,
//! so the code is entered as text. Mirrors the scan of `web_app`; the server decides what is recorded.

use crate::controllers::AppController;
use crate::controllers::academic::student::campaign::attendance_scan::{ScanController, ScanState};
use crate::library::i18n::Msg;
use crate::views::components::widgets::{button, note};
use gpui::{AppContext, Context, Entity, FontWeight, Subscription, Window, colors::Colors, div, prelude::*, rgb_to_hsla};
use gpui_ce_elements::editable_text::{EditableTextState, StringStorage, actions::Enter, text_input};

pub struct ScanView {
    app: Entity<AppController>,
    controller: Entity<ScanController>,
    code: Entity<EditableTextState>,
    _subs: [Subscription; 2],
}

impl ScanView {
    pub fn new(app: Entity<AppController>, cx: &mut Context<Self>) -> Self {
        let controller = cx.new(|_| ScanController::new(app.clone()));
        let code = cx.new(|cx| EditableTextState::new(StringStorage::default(), cx));
        let subs = [cx.observe(&app, |_, _, cx| cx.notify()), cx.observe(&controller, |_, _, cx| cx.notify())];
        Self { app, controller, code, _subs: subs }
    }

    fn send(&mut self, cx: &mut Context<Self>) {
        let pasted = self.code.read(cx).as_str().to_string();
        self.controller.update(cx, |c, cx| c.send(&pasted, cx));
    }
}

impl Render for ScanView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = Colors::for_appearance(window);
        let lang = self.app.read(cx).lang;
        let state = self.controller.read(cx).state.clone();
        let sending = matches!(state, ScanState::Sending);

        let outcome = match &state {
            ScanState::Recorded(done) => Some(div().text_sm().child(format!("{} · {} {} · {}", Msg::ScanRecorded.text(lang), Msg::Meeting.text(lang), done.sequence, done.attend_type.name))),
            ScanState::Failed(_) => state.failure_text(lang).map(|t| div().text_sm().text_color(gpui::red()).child(format!("{} {t}", Msg::ScanFailed.text(lang)))),
            ScanState::Sending => Some(note(Msg::Processing.text(lang), &colors)),
            ScanState::Idle => None,
        };
        div()
            .id("attendance-scan")
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_3()
            .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).child(Msg::ScanAttendance.text(lang)))
            .child(note(Msg::ScanIntro.text(lang), &colors))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .on_action(cx.listener(|this, _: &Enter, _, cx| this.send(cx)))
                    .child(
                        text_input("scan-code")
                            .state(self.code.downgrade())
                            .placeholder(Msg::ScanPlaceholder.text(lang))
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
                    .child(button("scan-send", Msg::ScanSend.text(lang), !sending, &colors).when(!sending, |d| d.on_click(cx.listener(|this, _, _, cx| this.send(cx))))),
            )
            .children(outcome)
    }
}
