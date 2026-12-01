pub mod app;
pub mod auth;
pub mod enrollment;
pub mod list;
pub mod print;
pub mod rectorat;
pub mod student;
pub mod student_data;

pub use app::{AppController, Route};
pub use auth::AuthController;
pub use student::StudentController;
