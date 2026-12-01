use gpui::{Div, ElementId, SharedString, Stateful, colors::Colors, div, prelude::*};

/// A bordered button. A disabled one is dimmed and shows no hover; attach `on_click` only when enabled.
pub fn button(id: impl Into<ElementId>, label: impl Into<SharedString>, enabled: bool, colors: &Colors) -> Stateful<Div> {
    div()
        .id(id.into())
        .flex_none()
        .px_3()
        .py_1()
        .rounded_lg()
        .border_1()
        .border_color(colors.border)
        .text_sm()
        .when(enabled, |d| d.cursor_pointer().hover(|s| s.opacity(0.8)))
        .when(!enabled, |d| d.opacity(0.5))
        .child(label.into())
}

/// Secondary text for loading and empty states.
pub fn note(text: impl Into<SharedString>, colors: &Colors) -> Div {
    div().text_sm().text_color(colors.disabled).child(text.into())
}
