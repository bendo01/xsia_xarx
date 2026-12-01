use serde::Deserialize;

/// An academic adviser, from the server's `CounsellorResponse`. The names are absent on a server
/// that predates them.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Adviser {
    #[serde(default)]
    pub lecturer_name: Option<String>,
    #[serde(default)]
    pub lecturer_nidn: Option<String>,
    #[serde(default)]
    pub decree_number: Option<String>,
    #[serde(default)]
    pub decree_date: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_with_and_without_names() {
        let named: Adviser = serde_json::from_str(r#"{"id":"c1","lecturer_name":"Sample","decree_date":"2025-08-01","decree_number":null}"#).unwrap();
        assert_eq!((named.lecturer_name.as_deref(), named.decree_date.as_deref(), named.decree_number), (Some("Sample"), Some("2025-08-01"), None));
        let bare: Adviser = serde_json::from_str(r#"{"id":"c1","lecturer_id":"l1"}"#).unwrap();
        assert!(bare.lecturer_name.is_none() && bare.lecturer_nidn.is_none());
    }
}
