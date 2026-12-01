use super::RoleKey;
use crate::dtos::auth::{LoginResponse, Role, User};
use std::fmt;

/// The authenticated session. Kept in memory only for now.
#[derive(Clone)]
pub struct Session {
    pub token: String,
    pub user: User,
}

impl fmt::Debug for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Session").field("token", &"<redacted>").field("user", &self.user).finish()
    }
}

impl Session {
    /// The role the user is acting as: the current one, otherwise the first (as in web_app).
    pub fn active_role(&self) -> Option<&Role> {
        let current = self.user.current_role_id.as_deref();
        self.user.roles.iter().find(|r| Some(r.id.as_str()) == current).or_else(|| self.user.roles.first())
    }

    pub fn role_key(&self) -> RoleKey {
        self.active_role().map_or(RoleKey::Other, |r| RoleKey::from_name(&r.name))
    }
}

impl From<LoginResponse> for Session {
    fn from(r: LoginResponse) -> Self {
        Self { token: r.token, user: r.user }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_role_falls_back_to_the_first_role() {
        let session = |current: Option<&str>| Session {
            token: String::new(),
            user: User {
                current_role_id: current.map(str::to_owned),
                roles: vec![
                    Role { id: "r1".into(), name: "Dosen".into(), ..Default::default() },
                    Role { id: "r2".into(), name: "Mahasiswa".into(), ..Default::default() },
                ],
                ..Default::default()
            },
        };
        assert_eq!(session(Some("r2")).role_key(), RoleKey::Student);
        assert_eq!(session(Some("gone")).role_key(), RoleKey::Lecturer);
        assert_eq!(session(None).role_key(), RoleKey::Lecturer);
        let empty = Session { token: String::new(), user: User::default() };
        assert_eq!(empty.role_key(), RoleKey::Other);
    }
}
