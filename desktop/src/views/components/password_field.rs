//! Masked single-line input. gpui-ce's text input has no masking, so this is a minimal
//! one: typing, backspace, and paste (ctrl/cmd+v). No caret movement or selection.

use crate::library::i18n::{Lang, Msg};
use gpui::{
    ClipboardItem, Context, ElementId, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent,
    Render, SharedString, Window, colors::Colors, div, prelude::*,
};

pub struct Submit;

pub struct PasswordField {
    id: &'static str,
    value: String,
    visible: bool,
    focus: FocusHandle,
    lang: Lang,
    placeholder: Option<SharedString>,
}

impl EventEmitter<Submit> for PasswordField {}

impl PasswordField {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self::with_id("password", cx)
    }

    pub fn with_id(id: &'static str, cx: &mut Context<Self>) -> Self {
        Self { id, value: String::new(), visible: false, focus: cx.focus_handle(), lang: Lang::default(), placeholder: None }
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.value.clear();
        cx.notify();
    }

    pub fn set_lang(&mut self, lang: Lang, cx: &mut Context<Self>) {
        self.lang = lang;
        cx.notify();
    }

    pub fn set_placeholder(&mut self, placeholder: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.placeholder = Some(placeholder.into());
        cx.notify();
    }
}

impl Focusable for PasswordField {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for PasswordField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = Colors::for_appearance(window);
        let focused = self.focus.is_focused(window);
        let shown = if self.visible {
            self.value.clone()
        } else {
            "•".repeat(self.value.chars().count())
        };
        let empty = self.value.is_empty();
        let placeholder = self.placeholder.clone().unwrap_or_else(|| Msg::Password.text(self.lang).into());

        div()
            .flex()
            .items_center()
            .gap_2()
            .w_full()
            .px_3()
            .py_2()
            .rounded_lg()
            .border_1()
            .border_color(if focused { colors.selected } else { colors.border })
            .bg(colors.container)
            .child(
                div()
                    .id(ElementId::from((self.id, 0usize)))
                    .flex_1()
                    .track_focus(&self.focus)
                    .cursor_text()
                    .text_color(if empty { colors.disabled } else { colors.text })
                    .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _w, cx| {
                        let ks = &ev.keystroke;
                        let m = &ks.modifiers;
                        match ks.key.as_str() {
                            "enter" => cx.emit(Submit),
                            "backspace" => {
                                this.value.pop();
                            }
                            "v" if m.control || m.platform => {
                                if let Some(text) = cx.read_from_clipboard().and_then(|c| c.text())
                                {
                                    this.value.push_str(text.lines().next().unwrap_or(""));
                                }
                            }
                            _ if m.control || m.platform || m.alt => return,
                            _ => match &ks.key_char {
                                Some(ch) => this.value.push_str(ch),
                                None => return,
                            },
                        }
                        cx.notify();
                    }))
                    .child(if empty {
                        placeholder.to_string()
                    } else {
                        shown + if focused { "▏" } else { "" }
                    }),
            )
            .child(
                div()
                    .id(ElementId::from((self.id, 1usize)))
                    .text_sm()
                    .text_color(colors.disabled)
                    .cursor_pointer()
                    .child(if self.visible { Msg::Hide } else { Msg::Show }.text(self.lang))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.visible = !this.visible;
                        cx.notify();
                    })),
            )
    }
}

// Silence unused import on platforms without clipboard text helpers.
#[allow(unused)]
fn _use(_: ClipboardItem) {}
