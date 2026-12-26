use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct NamedRef {
    #[serde(default)]
    pub name: Option<String>,
}

/// An institution unit (faculty, study program, bureau), from `UnitResponse`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Unit {
    pub id: String,
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub is_active: bool,
    #[serde(default)]
    pub institution_id: Option<String>,
    #[serde(default)]
    pub unit_type: Option<NamedRef>,
    #[serde(default)]
    pub education: Option<NamedRef>,
    #[serde(default)]
    pub parent: Option<NamedRef>,
}
