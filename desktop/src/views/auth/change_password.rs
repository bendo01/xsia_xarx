//! Change-password form for the signed-in user, mirroring `web_app/src/routes/account/change-password.tsx`.

use crate::controllers::AppController;
use crate::controllers::auth::change_password::ChangePasswordController;
use crate::library::i18n::{Lang, Msg};
use crate::views::components::password_field::{PasswordField, Submit};
use crate::views::components::widgets::{button, note};
use gpui::{AppContext, Context, Entity, FontWeight, Subscription, Window, colors::Colors, div, prelude::*, px};

pub struct ChangePasswordView {
    app: Entity<AppController>,
    controller: Entity<ChangePasswordController>,
    current: Entity<PasswordField>,
    next: Entity<PasswordField>,
    confirm: Entity<PasswordField>,
    cleared: u64,
    _subs: Vec<Subscription>,
}

impl ChangePasswordView {
    pub fn new(app: Entity<AppController>, cx: &mut Context<Self>) -> Self {
        let controller = cx.new(|_| ChangePasswordController::new(app.clone()));
        let current = cx.new(|cx| PasswordField::with_id("current-password", cx));
        let next = cx.new(|cx| PasswordField::with_id("new-password", cx));
        let confirm = cx.new(|cx| PasswordField::with_id("confirm-password", cx));
        let lang = app.read(cx).lang;
        Self::apply_lang(lang, &current, &next, &confirm, cx);

        let subs = vec![
            cx.observe(&app, |this, app, cx| {
                Self::apply_lang(app.read(cx).lang, &this.current, &this.next, &this.confirm, cx);
                cx.notify();
            }),
            cx.observe(&controller, |this, controller, cx| {
                let cleared = controller.read(cx).state.cleared;
                if cleared != this.cleared {
                    this.cleared = cleared;
                    this.current.update(cx, |p, cx| p.clear(cx));
                    this.next.update(cx, |p, cx| p.clear(cx));
                    this.confirm.update(cx, |p, cx| p.clear(cx));
                }
                cx.notify();
            }),
            cx.subscribe(&current, |this, _, _: &Submit, cx| this.submit(cx)),
            cx.subscribe(&next, |this, _, _: &Submit, cx| this.submit(cx)),
            cx.subscribe(&confirm, |this, _, _: &Submit, cx| this.submit(cx)),
        ];
        Self { app, controller, current, next, confirm, cleared: 0, _subs: subs }
    }

    fn apply_lang(
        lang: Lang,
        current: &Entity<PasswordField>,
        next: &Entity<PasswordField>,
        confirm: &Entity<PasswordField>,
        cx: &mut Context<Self>,
    ) {
        for (field, label) in [
            (current, Msg::CurrentPassword),
            (next, Msg::NewPassword),
            (confirm, Msg::ConfirmPassword),
        ] {
            field.update(cx, |p, cx| {
                p.set_lang(lang, cx);
                p.set_placeholder(label.text(lang), cx);
            });
        }
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        let current = self.current.read(cx).value().to_owned();
        let next = self.next.read(cx).value().to_owned();
        let confirm = self.confirm.read(cx).value().to_owned();
        self.controller.update(cx, |c, cx| c.submit(current, next, confirm, cx));
    }
}

impl Render for ChangePasswordView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = Colors::for_appearance(window);
        let lang = self.app.read(cx).lang;
        let state = self.controller.read(cx).state.clone();
        let save_label = if state.loading { Msg::Processing.text(lang) } else { Msg::Save.text(lang) };
        let error = state.error.as_ref().map(|e| e.text(lang));
        let success = state.success.as_ref().map(|m| m.clone().unwrap_or_else(|| Msg::PasswordChanged.text(lang).to_owned()));

        let field = |label: Msg, input: Entity<PasswordField>| {
            div().flex().flex_col().gap_1().child(div().text_sm().child(label.text(lang))).child(input)
        };

        div().flex().flex_col().items_start().child(
            div()
                .w_full()
                .max_w(px(500.))
                .flex()
                .flex_col()
                .rounded_lg()
                .border_1()
                .border_color(colors.border)
                .bg(colors.container)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .px_5()
                        .py_4()
                        .border_b_1()
                        .border_color(colors.border)
                        .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).child(Msg::ChangePassword.text(lang)))
                        .child(note(Msg::ChangePasswordDesc.text(lang), &colors)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .p_5()
                        .when_some(error, |d, msg| {
                            d.child(
                                div()
                                    .p_3()
                                    .rounded_md()
                                    .border_1()
                                    .border_color(gpui::red())
                                    .text_sm()
                                    .text_color(gpui::red())
                                    .child(msg),
                            )
                        })
                        .when_some(success, |d, msg| {
                            d.child(
                                div()
                                    .p_3()
                                    .rounded_md()
                                    .border_1()
                                    .border_color(colors.border)
                                    .text_sm()
                                    .child(msg),
                            )
                        })
                        .child(field(Msg::CurrentPassword, self.current.clone()))
                        .child(field(Msg::NewPassword, self.next.clone()))
                        .child(field(Msg::ConfirmPassword, self.confirm.clone()))
                        .child(
                            div().flex().child(
                                button("change-password-save", save_label, !state.loading, &colors)
                                    .when(!state.loading, |d| d.on_click(cx.listener(|this, _, _, cx| this.submit(cx)))),
                            ),
                        ),
                ),
        )
    }
}
