use serde::Deserialize;

/// A prospective student, from `CandidateResponse`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Candidate {
    pub id: String,
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub school_name: Option<String>,
    #[serde(default)]
    pub institution_id: Option<String>,
}
