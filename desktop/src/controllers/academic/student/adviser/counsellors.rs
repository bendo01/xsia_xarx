//! Academic advisers.

use crate::controllers::list::{Cursor, ListError};
use crate::dtos::academic::student::Adviser;
use crate::dtos::common::Page;
use crate::services::api::ApiClient;

const PAGE_SIZE: &str = "20";

/// Academic advisers; the server limits them to the active student.
pub fn advisers() -> impl Fn(&ApiClient, &Cursor) -> Result<Page<Adviser>, ListError> + Send + Sync {
    |api, cursor| {
        let page = cursor.page.to_string();
        Ok(api.get("academic/student/adviser/counsellors", &[("page", page.as_str()), ("page_size", PAGE_SIZE)])?)
    }
}
