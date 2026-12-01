//! Institution settings.

/// Institution to use when a rectorat role has none (web_app's `VITE_CURRENT_INSTITUTION_ID`).
pub fn fallback_institution_id() -> Option<String> {
    std::env::var("XSIA_CURRENT_INSTITUTION_ID").ok().filter(|id| !id.trim().is_empty())
}
