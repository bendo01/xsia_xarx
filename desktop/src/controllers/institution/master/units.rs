//! Institution units (faculties, study programs, bureaus) for the rectorat role.

use crate::controllers::list::{Cursor, ListError, resolve_institution};
use crate::dtos::common::Page;
use crate::dtos::institution::master::Unit;
use crate::services::api::ApiClient;
use std::sync::OnceLock;

const PAGE_SIZE: &str = "20";
const UNITS: &str = "institution/master/units";

pub fn institution_units(staff_id: Option<String>) -> impl Fn(&ApiClient, &Cursor) -> Result<Page<Unit>, ListError> + Send + Sync {
    let resolved: OnceLock<String> = OnceLock::new();
    move |api, cursor| {
        let institution_id = resolve_institution(api, &resolved, staff_id.as_deref())?;
        let page = cursor.page.to_string();
        let mut query = vec![
            ("institution_id", institution_id.as_str()),
            ("with_relations", "true"),
            ("page", page.as_str()),
            ("page_size", PAGE_SIZE),
        ];
        if !cursor.search.is_empty() {
            query.push(("name", cursor.search.as_str()));
        }
        let mut result: Page<Unit> = api.get(UNITS, &query)?;
        result.data.retain(|u| u.institution_id.as_deref().is_none_or(|id| id == institution_id));
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::stub::serve;

    #[test]
    fn resolves_institution_and_filters_units_by_name() {
        let staff = r#"{"unit_id":"aa-01"}"#;
        let unit = r#"{"institution_id":"bb-02"}"#;
        let units = r#"{"data":[
            {"id":"u1","code":"IF","name":"Informatika","is_active":true,"institution_id":"bb-02","unit_type":{"name":"Program Studi"},"education":{"name":"S1"},"parent":{"name":"FT"}},
            {"id":"u2","code":"XX","name":"Other","is_active":false,"institution_id":"cc-03"}
        ],"total":2,"page":1,"page_size":20,"total_pages":1}"#;
        let (base, server) = serve(&[("200 OK", staff), ("200 OK", unit), ("200 OK", units)]);
        let fetch = institution_units(Some("dd-04".into()));
        let page = fetch(&ApiClient::with_base(base), &Cursor { search: "info".into(), page: 1 }).unwrap();
        let requests = server.join().unwrap();
        assert!(requests[2].starts_with("GET /api/v1/institution/master/units?"), "{}", requests[2]);
        assert!(requests[2].contains("institution_id=bb-02"), "{}", requests[2]);
        assert!(requests[2].contains("with_relations=true"), "{}", requests[2]);
        assert!(requests[2].contains("name=info"), "{}", requests[2]);
        assert_eq!(page.data.len(), 1);
        assert_eq!(page.data[0].code.as_deref(), Some("IF"));
        assert_eq!(page.data[0].education.as_ref().and_then(|e| e.name.as_deref()), Some("S1"));
    }
}
