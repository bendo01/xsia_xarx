use serde::Deserialize;

/// An institution employee, from `EmployeeResponse`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Employee {
    pub id: String,
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub institution_id: Option<String>,
    #[serde(default)]
    pub decree_number: Option<String>,
    #[serde(default)]
    pub is_active: bool,
}
