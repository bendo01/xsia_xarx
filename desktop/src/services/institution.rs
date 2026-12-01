//! Which institution a rectorat role works in.

use super::api::{ApiClient, ApiError};
use serde_json::Value;

const ZERO_ID: &str = "00000000-0000-0000-0000-000000000000";

/// Follows staff -> unit -> institution, as `enrichRoles` in `web_app/src/server/auth.ts` does,
/// then falls back to `fallback`. `Ok(None)` when neither gives an id.
pub fn resolve(api: &ApiClient, staff_id: Option<&str>, fallback: Option<&str>) -> Result<Option<String>, ApiError> {
    let fallback = fallback.and_then(usable_id);
    let found = match staff_id.and_then(usable_id) {
        Some(staff_id) => from_staff(api, &staff_id),
        None => Ok(None),
    };
    match found {
        Ok(found) => Ok(found.or(fallback)),
        Err(error) if error.is_unauthorized() => Err(error),
        Err(_) if fallback.is_some() => Ok(fallback),
        Err(error) if error.status == Some(404) => Ok(None),
        Err(error) => Err(error),
    }
}

fn from_staff(api: &ApiClient, staff_id: &str) -> Result<Option<String>, ApiError> {
    let staff: Value = api.get(&format!("institution/master/staffes/{staff_id}"), &[])?;
    let Some(unit_id) = field(&staff, "unit_id") else { return Ok(None) };
    let unit: Value = api.get(&format!("institution/master/units/{unit_id}"), &[])?;
    Ok(field(&unit, "institution_id"))
}

/// A usable id in the record, which may be wrapped in `data`.
fn field(body: &Value, name: &str) -> Option<String> {
    let record = body.get("data").unwrap_or(body);
    record[name].as_str().and_then(usable_id)
}

/// Ids end up in URL paths, so only UUID characters pass; the nil UUID means "not set".
fn usable_id(id: &str) -> Option<String> {
    let id = id.trim();
    let valid = !id.is_empty() && id != ZERO_ID && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-');
    valid.then(|| id.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::stub::serve;

    #[test]
    fn follows_staff_to_unit_to_institution() {
        let (base, server) = serve(&[("200 OK", r#"{"unit_id":"aa-01"}"#), ("200 OK", r#"{"data":{"institution_id":"bb-02"}}"#)]);
        let found = resolve(&ApiClient::with_base(base), Some("cc-03"), Some("dd-04")).unwrap();
        let requests = server.join().unwrap();
        assert_eq!(found.as_deref(), Some("bb-02"));
        assert!(requests[0].starts_with("GET /api/v1/institution/master/staffes/cc-03 "), "{}", requests[0]);
        assert!(requests[1].starts_with("GET /api/v1/institution/master/units/aa-01 "), "{}", requests[1]);
    }

    #[test]
    fn falls_back_when_the_lookup_finds_nothing() {
        let (base, server) = serve(&[("404 Not Found", "{}")]);
        let found = resolve(&ApiClient::with_base(base), Some("cc-03"), Some("dd-04")).unwrap();
        server.join().unwrap();
        assert_eq!(found.as_deref(), Some("dd-04"));
    }

    #[test]
    fn gives_nothing_without_a_staff_record_or_fallback() {
        let api = ApiClient::with_base("http://127.0.0.1:1".into());
        assert_eq!(resolve(&api, None, None), Ok(None));
        assert_eq!(resolve(&api, Some(ZERO_ID), Some("not an id")), Ok(None));
        let (base, server) = serve(&[("200 OK", r#"{"unit_id":null}"#)]);
        assert_eq!(resolve(&ApiClient::with_base(base), Some("cc-03"), None), Ok(None));
        server.join().unwrap();
    }

    #[test]
    fn an_expired_session_is_reported_even_with_a_fallback() {
        let (base, server) = serve(&[("401 Unauthorized", "{}")]);
        let result = resolve(&ApiClient::with_base(base), Some("cc-03"), Some("dd-04"));
        server.join().unwrap();
        assert!(result.unwrap_err().is_unauthorized());
    }
}
