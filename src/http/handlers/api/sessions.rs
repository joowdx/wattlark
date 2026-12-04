//! Logging in and out (`POST /login`, `POST /logout`) and who is logged in (`GET /me`).

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::http::{NoContent, StatusCode};
use laravel::prelude::*;

use crate::actions::Refusal;
use crate::http::resources::UserResource;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct StoreSession {
    #[validate(required)]
    pub login: String,
    #[validate(required)]
    pub password: Password,
}

pub async fn show(Authenticated(user): Authenticated<User>) -> Json<UserResource> {
    Json(user.into())
}

pub async fn store(
    auth: Auth<User>,
    Valid(input): Valid<StoreSession>,
) -> laravel::Result<Json<UserResource>> {
    let user = auth
        .attempt(&input.login, &input.password)
        .await
        .map_err(|_| {
            Refusal::error(
                StatusCode::UNAUTHORIZED,
                "bad_credentials",
                None,
                "wrong login or password",
            )
        })?;
    Ok(Json(user.into()))
}

pub async fn destroy(auth: Auth<User>) -> laravel::Result<NoContent> {
    auth.logout().await?;
    Ok(NoContent)
}
