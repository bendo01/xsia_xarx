//! State and actions. Domain controllers sit on the same paths as `server/src/controllers/`.

pub mod academic;
pub mod app;
pub mod auth;
pub mod institution;
pub mod list;

pub use app::{AppController, Route};
pub use auth::AuthController;
pub use list::ListController;
