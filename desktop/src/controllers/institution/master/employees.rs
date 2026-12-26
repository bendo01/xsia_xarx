//! Institution employees for the rectorat role.

use crate::controllers::list::{Cursor, ListError, resolve_institution};
use crate::dtos::common::Page;
use crate::dtos::institution::master::Employee;
use crate::services::api::ApiClient;
use std::sync::OnceLock;

const PAGE_SIZE: &str = "20";
const EMPLOYEES: &str = "institution/master/employees";

/// The API cannot filter employees by institution, so rows belonging to another institution are dropped.
pub fn institution_employees(staff_id: Option<String>) -> impl Fn(&ApiClient, &Cursor) -> Result<Page<Employee>, ListError> + Send + Sync {
    let resolved: OnceLock<String> = OnceLock::new();
    move |api, cursor| {
        let institution_id = resolve_institution(api, &resolved, staff_id.as_deref())?;
        let page = cursor.page.to_string();
        let mut query = vec![("page", page.as_str()), ("page_size", PAGE_SIZE)];
        if !cursor.search.is_empty() {
            query.push(("name", cursor.search.as_str()));
        }
        let mut result: Page<Employee> = api.get(EMPLOYEES, &query)?;
        result.data.retain(|e| e.institution_id.as_deref().is_none_or(|id| id == institution_id));
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::stub::serve;

    #[test]
    fn filters_employees_by_name_and_drops_other_institutions() {
        let staff = r#"{"unit_id":"aa-01"}"#;
        let unit = r#"{"institution_id":"bb-02"}"#;
        let body = r#"{"data":[
            {"id":"e1","code":"E01","name":"Alice","institution_id":"bb-02","decree_number":"SK-1","is_active":true},
            {"id":"e2","code":"E02","name":"Bob","institution_id":"cc-03","is_active":false}
        ],"total":2,"page":1,"page_size":20,"total_pages":1}"#;
        let (base, server) = serve(&[("200 OK", staff), ("200 OK", unit), ("200 OK", body)]);
        let fetch = institution_employees(Some("dd-04".into()));
        let page = fetch(&ApiClient::with_base(base), &Cursor { search: "ali".into(), page: 1 }).unwrap();
        let requests = server.join().unwrap();
        assert!(requests[2].starts_with("GET /api/v1/institution/master/employees?"), "{}", requests[2]);
        assert!(requests[2].contains("name=ali"), "{}", requests[2]);
        assert_eq!(page.data.len(), 1);
        assert_eq!(page.data[0].name, "Alice");
    }
}
