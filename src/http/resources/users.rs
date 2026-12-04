use serde::Serialize;

use crate::models::{Role, User};

/// `user = {id, login, role}` (001 http-api.md).
#[derive(Debug, Serialize)]
pub struct UserResource {
    pub id: i64,
    pub login: String,
    pub role: Role,
}

impl From<User> for UserResource {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            login: user.login,
            role: user.role,
        }
    }
}
