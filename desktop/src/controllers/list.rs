//! Paged, searchable, read-only lists. One controller serves every such screen.

use crate::config::fallback_institution_id;
use crate::controllers::AppController;
use crate::library::i18n::{Lang, Msg};
use crate::dtos::common::Page;
use crate::services::api::{ApiClient, ApiError};
use crate::services::institution;
use gpui::{AppContext, Context, Entity, Task};
use std::sync::{Arc, OnceLock};

/// Resolves and caches the active rectorat role's institution id for paged list fetchers.
pub fn resolve_institution(api: &ApiClient, resolved: &OnceLock<String>, staff_id: Option<&str>) -> Result<String, ListError> {
    if let Some(id) = resolved.get() {
        return Ok(id.clone());
    }
    let found = institution::resolve(api, staff_id, fallback_institution_id().as_deref())?;
    let id = found.ok_or(ListError::NoInstitution)?;
    Ok(resolved.get_or_init(|| id).clone())
}

/// Which part of the list is wanted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cursor {
    pub search: String,
    pub page: u64,
}

impl Default for Cursor {
    fn default() -> Self {
        Self { search: String::new(), page: 1 }
    }
}

impl Cursor {
    /// A new search starts from the first page.
    pub fn searching(&self, search: &str) -> Self {
        Self { search: search.trim().to_owned(), page: 1 }
    }

    pub fn previous(&self) -> Option<Self> {
        (self.page > 1).then(|| Self { page: self.page - 1, ..self.clone() })
    }

    pub fn next(&self, total_pages: u64) -> Option<Self> {
        (self.page < total_pages).then(|| Self { page: self.page + 1, ..self.clone() })
    }
}

#[derive(Debug, Clone)]
pub enum ListError {
    Api(ApiError),
    NoInstitution,
}

impl ListError {
    pub fn text(&self, lang: Lang) -> String {
        match self {
            Self::Api(e) => e.text(lang),
            Self::NoInstitution => Msg::NoInstitution.text(lang).to_owned(),
        }
    }
}

impl From<ApiError> for ListError {
    fn from(error: ApiError) -> Self {
        Self::Api(error)
    }
}

#[derive(Debug, Clone)]
pub struct ListState<T> {
    pub cursor: Cursor,
    pub loading: bool,
    pub error: Option<ListError>,
    pub items: Vec<T>,
    pub total: u64,
    pub total_pages: u64,
}

/// Blocking: loads one page. Runs on the background executor.
type Fetch<T> = Arc<dyn Fn(&ApiClient, &Cursor) -> Result<Page<T>, ListError> + Send + Sync>;

pub struct ListController<T> {
    pub state: ListState<T>,
    app: Entity<AppController>,
    fetch: Fetch<T>,
    task: Option<Task<()>>,
}

impl<T: Send + 'static> ListController<T> {
    pub fn new(app: Entity<AppController>, fetch: impl Fn(&ApiClient, &Cursor) -> Result<Page<T>, ListError> + Send + Sync + 'static) -> Self {
        let state = ListState { cursor: Cursor::default(), loading: false, error: None, items: Vec::new(), total: 0, total_pages: 0 };
        Self { state, app, fetch: Arc::new(fetch), task: None }
    }

    /// Loads `cursor`. Replacing `task` drops an older request, so a late answer cannot overwrite a newer one.
    pub fn load(&mut self, cursor: Cursor, cx: &mut Context<Self>) {
        let Some(token) = self.app.read(cx).session.as_ref().map(|s| s.token.clone()) else { return };
        self.state.cursor = cursor.clone();
        self.state.loading = true;
        self.state.error = None;
        cx.notify();

        let fetch = self.fetch.clone();
        let app = self.app.clone();
        self.task = Some(cx.spawn(async move |this, cx| {
            let result = cx.background_spawn(async move { fetch(&ApiClient::new().with_token(token), &cursor) }).await;
            this.update(cx, |this, cx| {
                this.state.loading = false;
                match result {
                    Ok(page) => {
                        this.state.items = page.data;
                        this.state.total = page.total;
                        this.state.total_pages = page.total_pages;
                    }
                    Err(ListError::Api(e)) if e.is_unauthorized() => app.update(cx, |app, cx| app.sign_out(cx)),
                    Err(error) => {
                        this.state.items.clear();
                        this.state.error = Some(error);
                    }
                }
                cx.notify();
            })
            .ok();
        }));
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        self.load(self.state.cursor.clone(), cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paging_stays_inside_the_list_and_a_search_starts_over() {
        let first = Cursor::default();
        assert_eq!(first.previous(), None);
        assert_eq!(first.next(1), None);
        assert_eq!(first.next(0), None);
        let second = first.next(3).unwrap();
        assert_eq!(second.page, 2);
        assert_eq!(second.previous(), Some(first.clone()));
        assert_eq!(second.searching("  ani "), Cursor { search: "ani".into(), page: 1 });
    }
}
