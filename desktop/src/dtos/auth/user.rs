use super::Role;
use serde::{Deserialize, Deserializer, Serialize};
use std::fmt;

#[derive(Clone, Serialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

impl fmt::Debug for LoginRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoginRequest").field("email", &self.email).field("password", &"<redacted>").finish()
    }
}

/// The server's `UserResponse`, without secrets (`password`, `api_key`, tokens) and audit columns.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct User {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub current_role_id: Option<String>,
    #[serde(default)]
    pub individual_id: Option<String>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub roles: Vec<Role>,
}

/// The server types `roles` as optional, so it may send `null`.
fn null_as_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Ok(Option::deserialize(deserializer)?.unwrap_or_default())
}

#[derive(Clone, Deserialize)]
pub struct LoginResponse {
    pub token: String,
    #[serde(default)]
    pub user: User,
}

impl fmt::Debug for LoginResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoginResponse").field("token", &"<redacted>").field("user", &self.user).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::auth::Session;

    #[test]
    fn login_response_keeps_role_fields_and_ignores_the_rest() {
        let body = r#"{
            "token": "t",
            "user": {
                "id": "u1", "name": "Sample User", "email": "sample@example.test",
                "api_key": "ignored", "password": "", "is_active": true,
                "current_role_id": "r1", "individual_id": "i1",
                "roles": [{
                    "id": "r1", "name": "Mahasiswa", "position_type_id": "p1",
                    "roleable_id": "s1", "roleable_type": "student", "created_at": "2026-01-01T00:00:00"
                }]
            }
        }"#;
        let user = serde_json::from_str::<LoginResponse>(body).unwrap().user;
        let role = &user.roles[0];
        assert_eq!((user.id.as_str(), user.individual_id.as_deref()), ("u1", Some("i1")));
        assert_eq!(role.position_type_id.as_deref(), Some("p1"));
        assert_eq!((role.roleable_id.as_deref(), role.roleable_type.as_deref()), (Some("s1"), Some("student")));
    }

    #[test]
    fn null_roles_become_an_empty_list() {
        for body in [r#"{"id":"u1","roles":null}"#, r#"{"id":"u1"}"#] {
            let user: User = serde_json::from_str(body).unwrap();
            assert!(user.roles.is_empty(), "{body}");
        }
    }

    #[test]
    fn debug_output_hides_secrets() {
        let request = LoginRequest { email: "a@example.test".into(), password: "hunter2".into() };
        let response = LoginResponse { token: "tok-secret".into(), user: User::default() };
        assert!(!format!("{request:?}").contains("hunter2"));
        assert!(!format!("{response:?}").contains("tok-secret"));
        assert!(!format!("{:?}", Session::from(response)).contains("tok-secret"));
    }
}
