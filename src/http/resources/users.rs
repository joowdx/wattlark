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
