//! Runtime configuration, read from the environment.

pub mod api;
pub mod institution;

pub use api::api_base_url;
pub use institution::fallback_institution_id;
