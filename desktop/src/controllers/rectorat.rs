//! Data sources of the rectorat screens.

use crate::config::fallback_institution_id;
use crate::controllers::list::{Cursor, ListError};
use crate::models::academic::student::Student;
use crate::models::common::Page;
use crate::services::api::ApiClient;
use crate::services::institution;
use std::sync::OnceLock;

const PAGE_SIZE: &str = "20";

/// All students of the institution behind the role whose staff record is `staff_id`.
/// The list is never requested without an institution.
pub fn students(staff_id: Option<String>) -> impl Fn(&ApiClient, &Cursor) -> Result<Page<Student>, ListError> + Send + Sync {
    let resolved: OnceLock<String> = OnceLock::new();
    move |api, cursor| {
        let institution_id = match resolved.get() {
            Some(id) => id.clone(),
            None => {
                let found = institution::resolve(api, staff_id.as_deref(), fallback_institution_id().as_deref())?;
                let id = found.ok_or(ListError::NoInstitution)?;
                resolved.get_or_init(|| id).clone()
            }
        };
        let page = cursor.page.to_string();
        let mut query = vec![
            ("institution_id", institution_id.as_str()),
            ("page", page.as_str()),
            ("page_size", PAGE_SIZE),
            ("sort_by", "code"),
            ("sort_dir", "asc"),
        ];
        if !cursor.search.is_empty() {
            query.push(("search", cursor.search.as_str()));
        }
        Ok(api.get("academic/student/master/students", &query)?)
    }
}
