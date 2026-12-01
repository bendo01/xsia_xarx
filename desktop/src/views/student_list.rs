//! The rectorat's student list: search box, table and pager.

use crate::controllers::list::{Cursor, ListController, ListState};
use crate::controllers::{AppController, rectorat};
use crate::i18n::{Lang, Msg};
use crate::models::academic::student::Student;
use crate::views::table::{Column, table};
use crate::views::widgets::{button, note};
use gpui::{AppContext, Context, Entity, Subscription, Window, colors::Colors, div, prelude::*, rgb_to_hsla};
use gpui_ce_elements::editable_text::{EditableTextState, StringStorage, actions::Enter, text_input};

pub struct StudentListView {
    app: Entity<AppController>,
    list: Entity<ListController<Student>>,
    search: Entity<EditableTextState>,
    _subs: [Subscription; 2],
}

impl StudentListView {
    pub fn new(app: Entity<AppController>, cx: &mut Context<Self>) -> Self {
        let staff_id = app.read(cx).session.as_ref().and_then(|s| s.active_role()).and_then(|r| r.roleable_id.clone());
        let list = cx.new(|_| ListController::new(app.clone(), rectorat::students(staff_id)));
        let search = cx.new(|cx| EditableTextState::new(StringStorage::default(), cx));
        let subs = [cx.observe(&app, |_, _, cx| cx.notify()), cx.observe(&list, |_, _, cx| cx.notify())];
        list.update(cx, |l, cx| l.load(Cursor::default(), cx));
        Self { app, list, search, _subs: subs }
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        let text = self.search.read(cx).as_str().to_string();
        self.list.update(cx, |l, cx| l.load(l.state.cursor.searching(&text), cx));
    }

    fn go(&mut self, cursor: Cursor, cx: &mut Context<Self>) {
        self.list.update(cx, |l, cx| l.load(cursor, cx));
    }

    fn pager(&self, state: &ListState<Student>, lang: Lang, colors: &Colors, cx: &mut Context<Self>) -> impl IntoElement {
        let previous = state.cursor.previous().filter(|_| !state.loading);
        let next = state.cursor.next(state.total_pages).filter(|_| !state.loading);
        let position = format!(
            "{} {} {} {} · {} {}",
            Msg::PageWord.text(lang),
            state.cursor.page,
            Msg::OfWord.text(lang),
            state.total_pages.max(1),
            state.total,
            Msg::TotalWord.text(lang)
        );
        let step = |id: &'static str, label: Msg, target: Option<Cursor>, cx: &mut Context<Self>| {
            button(id, label.text(lang), target.is_some(), colors)
                .when_some(target, |d, cursor| d.on_click(cx.listener(move |this, _, _, cx| this.go(cursor.clone(), cx))))
        };
        div()
            .flex()
            .items_center()
            .gap_3()
            .child(step("previous-page", Msg::Previous, previous, cx))
            .child(note(position, colors))
            .child(step("next-page", Msg::Next, next, cx))
    }
}

impl Render for StudentListView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = Colors::for_appearance(window);
        let lang = self.app.read(cx).lang;
        let state = self.list.read(cx).state.clone();

        let search = div()
            .flex()
            .gap_2()
            .on_action(cx.listener(|this, _: &Enter, _, cx| this.submit(cx)))
            .child(
                text_input("student-search")
                    .state(self.search.downgrade())
                    .placeholder(Msg::SearchStudent.text(lang))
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
            .child(button("student-search-submit", Msg::Search.text(lang), true, &colors).on_click(cx.listener(|this, _, _, cx| this.submit(cx))));

        let body = if state.loading {
            note(Msg::Loading.text(lang), &colors).into_any_element()
        } else if let Some(error) = &state.error {
            let retry = button("student-list-retry", Msg::Retry.text(lang), true, &colors)
                .on_click(cx.listener(|this, _, _, cx| this.list.update(cx, |l, cx| l.reload(cx))));
            div().flex().flex_col().items_start().gap_2().child(div().text_sm().text_color(gpui::red()).child(error.text(lang))).child(retry).into_any_element()
        } else if state.items.is_empty() {
            note(Msg::NoData.text(lang), &colors).into_any_element()
        } else {
            let columns: [Column; 4] = [
                (Msg::StudentNumber.text(lang).into(), Some(140.)),
                (Msg::Student.text(lang).into(), None),
                (Msg::StudyProgram.text(lang).into(), Some(240.)),
                (Msg::Status.text(lang).into(), Some(110.)),
            ];
            let dash = || "-".to_owned();
            let rows = state
                .items
                .iter()
                .map(|s| vec![s.code.clone(), s.name.clone(), s.unit_name.clone().unwrap_or_else(dash), s.status_name.clone().unwrap_or_else(dash)])
                .collect();
            table(&columns, rows, &colors).into_any_element()
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .child(search)
            .child(div().id("student-list-rows").flex_1().min_h_0().overflow_y_scroll().child(body))
            .child(self.pager(&state, lang, &colors, cx))
    }
}
