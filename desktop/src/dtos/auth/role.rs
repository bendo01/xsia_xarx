use serde::Deserialize;

/// The server's `RoleResponse` without its audit columns.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Role {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    #[allow(dead_code)]
    pub position_type_id: Option<String>,
    /// Id of the record the role acts for (a student, lecturer, unit, ...).
    #[serde(default)]
    pub roleable_id: Option<String>,
    #[serde(default)]
    #[allow(dead_code)]
    pub roleable_type: Option<String>,
}
