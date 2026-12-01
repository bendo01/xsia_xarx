//! A screen showing one paged list: optional search box, table and pager.

use crate::controllers::list::{Cursor, ListController, ListError, ListState};
use crate::controllers::AppController;
use crate::library::i18n::{Lang, Msg};
use crate::dtos::common::Page;
use crate::services::api::ApiClient;
use crate::views::components::table::{Column, table_with_actions};
use crate::views::components::widgets::{button, note};
use gpui::{AnyElement, AppContext, Context, Div, Entity, EventEmitter, Subscription, Window, colors::Colors, div, prelude::*, rgb_to_hsla};
use gpui_ce_elements::editable_text::{EditableTextState, StringStorage, actions::Enter, text_input};

/// How a list looks. Plain functions, so the language can change at any time.
pub struct ListLayout<T> {
    pub columns: fn(Lang) -> Vec<Column>,
    /// Cells of the item at this position (starting at 0 on each page)
    pub cells: fn(usize, &T, Lang) -> Vec<String>,
    /// Placeholder of the search box; `None` for a list without search
    pub search: Option<Msg>,
    /// Label of the button on each row; `None` for no button
    pub open: Option<Msg>,
    pub empty: Msg,
}

/// The button of a row was clicked.
pub struct Opened<T>(pub T);

pub struct ListScreen<T> {
    app: Entity<AppController>,
    list: Entity<ListController<T>>,
    layout: ListLayout<T>,
    search: Entity<EditableTextState>,
    _subs: [Subscription; 2],
}

impl<T: 'static> EventEmitter<Opened<T>> for ListScreen<T> {}

impl<T: Clone + Send + 'static> ListScreen<T> {
    pub fn new(
        app: Entity<AppController>,
        layout: ListLayout<T>,
        fetch: impl Fn(&ApiClient, &Cursor) -> Result<Page<T>, ListError> + Send + Sync + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        let list = cx.new(|_| ListController::new(app.clone(), fetch));
        let search = cx.new(|cx| EditableTextState::new(StringStorage::default(), cx));
        let subs = [cx.observe(&app, |_, _, cx| cx.notify()), cx.observe(&list, |_, _, cx| cx.notify())];
        list.update(cx, |l, cx| l.load(Cursor::default(), cx));
        Self { app, list, layout, search, _subs: subs }
    }

    /// The loaded list, for screens that summarise it.
    pub fn list(&self) -> &Entity<ListController<T>> {
        &self.list
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        let text = self.search.read(cx).as_str().to_string();
        self.list.update(cx, |l, cx| l.load(l.state.cursor.searching(&text), cx));
    }

    fn search_row(&self, placeholder: Msg, lang: Lang, colors: &Colors, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .gap_2()
            .on_action(cx.listener(|this, _: &Enter, _, cx| this.submit(cx)))
            .child(
                text_input("list-search")
                    .state(self.search.downgrade())
                    .placeholder(placeholder.text(lang))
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
            .child(button("list-search-submit", Msg::Search.text(lang), true, colors).on_click(cx.listener(|this, _, _, cx| this.submit(cx))))
    }

    fn body(&self, state: &ListState<T>, lang: Lang, colors: &Colors, cx: &mut Context<Self>) -> AnyElement {
        if state.loading {
            return note(Msg::Loading.text(lang), colors).into_any_element();
        }
        if let Some(error) = &state.error {
            let retry = button("list-retry", Msg::Retry.text(lang), true, colors)
                .on_click(cx.listener(|this, _, _, cx| this.list.update(cx, |l, cx| l.reload(cx))));
            return div().flex().flex_col().items_start().gap_2().child(div().text_sm().text_color(gpui::red()).child(error.text(lang))).child(retry).into_any_element();
        }
        if state.items.is_empty() {
            return note(self.layout.empty.text(lang), colors).into_any_element();
        }
        let rows = state
            .items
            .iter()
            .enumerate()
            .map(|(i, item)| {
                let action = self.layout.open.map(|label| {
                    let item = item.clone();
                    button(("open-row", i), label.text(lang), true, colors)
                        .on_click(cx.listener(move |_, _, _, cx| cx.emit(Opened(item.clone()))))
                        .into_any_element()
                });
                ((self.layout.cells)(i, item, lang), action)
            })
            .collect();
        table_with_actions(&(self.layout.columns)(lang), rows, colors).into_any_element()
    }

    fn pager(&self, state: &ListState<T>, lang: Lang, colors: &Colors, cx: &mut Context<Self>) -> Div {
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
            button(id, label.text(lang), target.is_some(), colors).when_some(target, |d, cursor| {
                d.on_click(cx.listener(move |this, _, _, cx| this.list.update(cx, |l, cx| l.load(cursor.clone(), cx))))
            })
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

impl<T: Clone + Send + 'static> Render for ListScreen<T> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = Colors::for_appearance(window);
        let lang = self.app.read(cx).lang;
        let state = self.list.read(cx).state.clone();
        let search = self.layout.search.map(|placeholder| self.search_row(placeholder, lang, &colors, cx));
        let body = self.body(&state, lang, &colors, cx);
        let pager = self.pager(&state, lang, &colors, cx);

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .children(search)
            .child(div().id("list-rows").flex_1().min_h_0().overflow_y_scroll().child(body))
            .child(pager)
    }
}
