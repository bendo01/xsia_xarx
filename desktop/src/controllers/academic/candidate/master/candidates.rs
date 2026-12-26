//! Prospective students (candidates) of an institution for the rectorat role.

use crate::controllers::list::{Cursor, ListError, resolve_institution};
use crate::dtos::academic::candidate::master::Candidate;
use crate::dtos::common::Page;
use crate::services::api::ApiClient;
use std::sync::OnceLock;

const PAGE_SIZE: &str = "20";
const CANDIDATES: &str = "academic/candidate/master/candidates";

pub fn institution_candidates(staff_id: Option<String>) -> impl Fn(&ApiClient, &Cursor) -> Result<Page<Candidate>, ListError> + Send + Sync {
    let resolved: OnceLock<String> = OnceLock::new();
    move |api, cursor| {
        let institution_id = resolve_institution(api, &resolved, staff_id.as_deref())?;
        let page = cursor.page.to_string();
        let mut query = vec![
            ("institution_id", institution_id.as_str()),
            ("page", page.as_str()),
            ("page_size", PAGE_SIZE),
        ];
        if !cursor.search.is_empty() {
            query.push(("name", cursor.search.as_str()));
        }
        let mut result: Page<Candidate> = api.get(CANDIDATES, &query)?;
        result.data.retain(|c| c.institution_id.as_deref().is_none_or(|id| id == institution_id));
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::stub::serve;

    #[test]
    fn filters_candidates_by_institution_and_name() {
        let staff = r#"{"unit_id":"aa-01"}"#;
        let unit = r#"{"institution_id":"bb-02"}"#;
        let body = r#"{"data":[
            {"id":"c1","code":"PMB-01","name":"Dina","school_name":"SMA 1","institution_id":"bb-02"},
            {"id":"c2","code":"PMB-02","name":"Eko","school_name":"SMA 2","institution_id":"cc-03"}
        ],"total":2,"page":1,"page_size":20,"total_pages":1}"#;
        let (base, server) = serve(&[("200 OK", staff), ("200 OK", unit), ("200 OK", body)]);
        let fetch = institution_candidates(Some("dd-04".into()));
        let page = fetch(&ApiClient::with_base(base), &Cursor { search: "dina".into(), page: 1 }).unwrap();
        let requests = server.join().unwrap();
        assert!(requests[2].starts_with("GET /api/v1/academic/candidate/master/candidates?"), "{}", requests[2]);
        assert!(requests[2].contains("institution_id=bb-02"), "{}", requests[2]);
        assert!(requests[2].contains("name=dina"), "{}", requests[2]);
        assert_eq!(page.data.len(), 1);
        assert_eq!(page.data[0].school_name.as_deref(), Some("SMA 1"));
    }
}
