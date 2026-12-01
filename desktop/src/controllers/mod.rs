pub mod app;
pub mod auth;
pub mod list;
pub mod rectorat;
pub mod student;

pub use app::{AppController, Route};
pub use auth::AuthController;
pub use student::StudentController;
