//! Plain data shared by services, controllers and views. No GPUI here.
//! Shapes follow `server/src/dtos/`, keeping only the fields the desktop app uses.

pub mod academic;
pub mod auth;
pub mod common;
pub mod navigation;

pub use auth::{LoginRequest, LoginResponse, Session};
