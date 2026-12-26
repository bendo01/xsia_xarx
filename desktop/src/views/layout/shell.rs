//! The signed-in window: header, role switcher, side menu and the current screen.

use crate::controllers::AppController;
use crate::controllers::academic::lecturer::master::lecturers::LecturerProfileController;
use crate::controllers::academic::student::master::students::StudentController;
use crate::library::i18n::Msg;
use crate::models::navigation::{Screen, menu};
use crate::views::academic::candidate::master::candidates;
use crate::views::academic::lecturer::master::lecturer_profile::lecturer_panel;
use crate::views::academic::lecturer::master::teaching::TeachingView;
use crate::views::academic::student::adviser::counsellors;
use crate::views::academic::student::campaign::attendance_scan::ScanView;
use crate::views::academic::student::campaign::student_activities::{self, ActivitiesView};
use crate::views::academic::student::master::{student_profile::student_panel, students};
use crate::views::auth::change_password::ChangePasswordView;
use crate::views::components::widgets::{button, note};
use crate::views::institution::master::{employees, units};
use gpui::{AnyView, AppContext, Context, Entity, FontWeight, Subscription, Window, anchored, colors::Colors, deferred, div, prelude::*, px};

enum Content {
    Student(Entity<StudentController>),
    Lecturer(Entity<LecturerProfileController>),
    View(AnyView),
    Placeholder,
}

pub struct ShellView {
    app: Entity<AppController>,
    content: Content,
    /// Screen and role the content was built for
    shown: (Screen, Option<String>),
    roles_open: bool,
    _app_sub: Subscription,
    content_sub: Option<Subscription>,
}

impl ShellView {
    pub fn new(app: Entity<AppController>, cx: &mut Context<Self>) -> Self {
        let app_sub = cx.observe(&app, |this, _, cx| {
            this.sync(cx);
            cx.notify();
        });
        let shown = Self::key(&app, cx);
        let (content, content_sub) = Self::build(shown.0, &app, cx);
        Self { app, content, shown, roles_open: false, _app_sub: app_sub, content_sub }
    }

    fn key(app: &Entity<AppController>, cx: &mut Context<Self>) -> (Screen, Option<String>) {
        let app = app.read(cx);
        (app.screen, app.session.as_ref().and_then(|s| s.active_role()).map(|r| r.id.clone()))
    }

    fn build(screen: Screen, app: &Entity<AppController>, cx: &mut Context<Self>) -> (Content, Option<Subscription>) {
        match screen {
            Screen::StudentProfile => {
                let student = cx.new(|_| StudentController::new(app.clone()));
                let sub = cx.observe(&student, |_, _, cx| cx.notify());
                student.update(cx, |s, cx| s.load(cx));
                (Content::Student(student), Some(sub))
            }
            Screen::LecturerProfile => {
                let lecturer = cx.new(|_| LecturerProfileController::new(app.clone()));
                let sub = cx.observe(&lecturer, |_, _, cx| cx.notify());
                lecturer.update(cx, |l, cx| l.load(cx));
                (Content::Lecturer(lecturer), Some(sub))
            }
            Screen::LecturerTeaching => (Content::View(cx.new(|cx| TeachingView::new(app.clone(), cx)).into()), None),
            Screen::StudentActivities => (Content::View(cx.new(|cx| ActivitiesView::new(app.clone(), cx)).into()), None),
            Screen::StudentAttendance => (Content::View(cx.new(|cx| ScanView::new(app.clone(), cx)).into()), None),
            Screen::StudentAdvisers => (Content::View(counsellors::advisers(app, cx)), None),
            Screen::StudentDirectory => (Content::View(students::admitted_students(app, cx)), None),
            Screen::RectUnits => (Content::View(units::institution_units(app, cx)), None),
            Screen::RectStudents => (Content::View(students::institution_students(app, cx)), None),
            Screen::RectStudentActivities => (Content::View(student_activities::institution_activities(app, cx)), None),
            Screen::RectCandidates => (Content::View(candidates::institution_candidates(app, cx)), None),
            Screen::RectEmployees => (Content::View(employees::institution_employees(app, cx)), None),
            Screen::ChangePassword => (Content::View(cx.new(|cx| ChangePasswordView::new(app.clone(), cx)).into()), None),
            _ => (Content::Placeholder, None),
        }
    }

    /// Rebuilds the content when the screen or the role changes.
    fn sync(&mut self, cx: &mut Context<Self>) {
        let key = Self::key(&self.app, cx);
        if key != self.shown && self.app.read(cx).session.is_some() {
            (self.content, self.content_sub) = Self::build(key.0, &self.app, cx);
            self.shown = key;
        }
    }

    fn role_switcher(&self, colors: &Colors, cx: &mut Context<Self>) -> impl IntoElement {
        let app = self.app.read(cx);
        let lang = app.lang;
        let switching = app.switching_role;
        let session = app.session.as_ref();
        let active = session.and_then(|s| s.active_role()).cloned();
        let roles = session.map(|s| s.user.roles.clone()).unwrap_or_default();
        let name = active.as_ref().map_or_else(|| Msg::NoRole.text(lang).to_owned(), |r| r.name.clone());
        let can_switch = roles.len() > 1 && !switching;
        let label = if switching { Msg::Processing.text(lang).to_owned() } else if roles.len() > 1 { format!("{name} ▾") } else { name };

        let trigger = button("role-switcher", label, can_switch, colors).when(can_switch, |d| {
            d.on_click(cx.listener(|this, _, _, cx| {
                this.roles_open = true;
                cx.notify();
            }))
        });

        div().child(trigger).when(self.roles_open, |d| {
            let list = div()
                .id("role-list")
                .occlude()
                .mt_1()
                .min_w(px(220.))
                .max_h(px(320.))
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .p_1()
                .rounded_lg()
                .border_1()
                .border_color(colors.border)
                .bg(colors.container)
                .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                    this.roles_open = false;
                    cx.notify();
                }))
                .children(roles.into_iter().enumerate().map(|(i, role)| {
                    let selected = active.as_ref().is_some_and(|a| a.id == role.id);
                    let id = role.id;
                    div()
                        .id(("role", i))
                        .px_3()
                        .py_1()
                        .rounded_md()
                        .text_sm()
                        .cursor_pointer()
                        .when(selected, |d| d.bg(colors.selected).text_color(colors.selected_text))
                        .hover(|s| s.opacity(0.8))
                        .child(role.name)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.roles_open = false;
                            this.app.update(cx, |app, cx| app.switch_role(id.clone(), cx));
                            cx.notify();
                        }))
                }));
            d.child(deferred(anchored().snap_to_window_with_margin(px(8.)).child(list)))
        })
    }

    fn header(&self, colors: &Colors, cx: &mut Context<Self>) -> impl IntoElement {
        let app = self.app.read(cx);
        let lang = app.lang;
        let user = app.session.as_ref().map(|s| s.user.name.clone()).unwrap_or_default();
        let title = app.screen.label().text(lang);
        let language = button("language", lang.switch_label(), true, colors)
            .on_click(cx.listener(|this, _, _, cx| this.app.update(cx, |a, cx| a.toggle_lang(cx))));
        let sign_out = button("sign-out", Msg::SignOut.text(lang), true, colors)
            .on_click(cx.listener(|this, _, _, cx| this.app.update(cx, |a, cx| a.sign_out(cx))));

        div()
            .flex()
            .items_center()
            .gap_3()
            .px_6()
            .py_3()
            .border_b_1()
            .border_color(colors.border)
            .child(div().flex_1().min_w_0().text_lg().font_weight(FontWeight::SEMIBOLD).child(title))
            .child(div().text_sm().child(user))
            .child(self.role_switcher(colors, cx))
            .child(language)
            .child(sign_out)
    }

    fn side_menu(&self, colors: &Colors, cx: &mut Context<Self>) -> impl IntoElement {
        let app = self.app.read(cx);
        let (lang, current, role) = (app.lang, app.screen, app.role_key());
        div()
            .id("side-menu")
            .w(px(230.))
            .flex_none()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_1()
            .p_2()
            .border_r_1()
            .border_color(colors.border)
            .children(menu(role).iter().enumerate().map(|(i, &screen)| {
                div()
                    .id(("menu", i))
                    .flex_none()
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .text_sm()
                    .cursor_pointer()
                    .when(screen == current, |d| d.bg(colors.selected).text_color(colors.selected_text))
                    .hover(|s| s.opacity(0.8))
                    .child(screen.label().text(lang))
                    .on_click(cx.listener(move |this, _, _, cx| this.app.update(cx, |a, cx| a.navigate(screen, cx))))
            }))
    }
}

impl Render for ShellView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = Colors::for_appearance(window);
        let app = self.app.read(cx);
        let lang = app.lang;
        let role_error = app.role_error.as_ref().map(|e| e.text(lang));

        let content = match &self.content {
            Content::Student(controller) => student_panel(controller, lang, &colors, cx).into_any_element(),
            Content::Lecturer(controller) => lecturer_panel(controller, lang, &colors, cx).into_any_element(),
            Content::View(view) => view.clone().into_any_element(),
            Content::Placeholder => note(Msg::NotAvailableYet.text(lang), &colors).into_any_element(),
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(colors.background)
            .text_color(colors.text)
            .child(self.header(&colors, cx))
            .when_some(role_error, |d, error| d.child(div().px_6().py_2().text_sm().text_color(gpui::red()).child(error)))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .child(self.side_menu(&colors, cx))
                    .child(div().flex_1().min_w_0().min_h_0().p_6().child(content)),
            )
    }
}
