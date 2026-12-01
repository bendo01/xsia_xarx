use serde::Deserialize;

/// A student identity (one person may hold several), from the server's `StudentResponse`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Student {
    pub id: String,
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub individual_id: Option<String>,
    #[serde(default)]
    pub unit_name: Option<String>,
    #[serde(default)]
    pub status_name: Option<String>,
    /// How the student was admitted
    #[serde(default)]
    pub selection_type_name: Option<String>,
    /// Registration date, `YYYY-MM-DD`
    #[serde(default)]
    pub registered: Option<String>,
}

/// The identity behind the active role (`preferred_id`), otherwise the first one.
pub fn pick_student<'a>(students: &'a [Student], preferred_id: Option<&str>) -> Option<&'a Student> {
    preferred_id
        .and_then(|id| students.iter().find(|s| s.id == id))
        .or_else(|| students.first())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_the_active_role_identity() {
        let students: Vec<Student> = serde_json::from_str(r#"[{"id":"s1","unit_name":null},{"id":"s2","code":"B2"}]"#).unwrap();
        let picked = |preferred| pick_student(&students, preferred).map(|s| s.id.as_str());
        assert_eq!(picked(Some("s2")), Some("s2"));
        assert_eq!(picked(Some("unit-id")), Some("s1"));
        assert_eq!(picked(None), Some("s1"));
        assert!(pick_student(&[], None).is_none());
    }
}
