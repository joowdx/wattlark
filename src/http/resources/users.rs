use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{Role, User};

/// `user = {id, login, role}` (001 http-api.md).
#[derive(Debug, Serialize)]
pub struct UserResource {
    pub id: Uuid,
    pub username: String,
    pub role: Role,
}

impl From<User> for UserResource {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            username: user.username,
            role: user.role,
        }
    }
}

/// `{user}`: what setup, login and `/me` answer.
#[derive(Debug, Serialize)]
pub struct SessionResource {
    pub user: UserResource,
}

impl From<User> for SessionResource {
    fn from(user: User) -> Self {
        Self { user: user.into() }
    }
}

/// A row of the `Attendants` page (003 contracts/ui-props.md); nothing of the password.
#[derive(Debug, Serialize)]
pub struct AttendantRow {
    pub id: Uuid,
    pub username: String,
    pub enabled: bool,
    pub open_shift: bool,
    pub created_ms: i64,
}

impl AttendantRow {
    pub fn new(user: User, open_shift: bool) -> Self {
        Self {
            id: user.id,
            username: user.username,
            enabled: user.enabled,
            open_shift,
            created_ms: user.created_ms,
        }
    }
}
