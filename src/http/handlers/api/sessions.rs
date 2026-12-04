//! Logging in and out (`POST /login`, `POST /logout`) and who is logged in (`GET /me`).

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::http::NoContent;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::logins;
use crate::http::resources::SessionResource;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct StoreSession {
    #[validate(required)]
    pub login: String,
    #[validate(required)]
    pub password: Password,
}

pub async fn show(Authenticated(user): Authenticated<User>) -> Json<SessionResource> {
    Json(user.into())
}

pub async fn store(
    auth: Auth<User>,
    input: ValidRequest<StoreSession>,
) -> laravel::Result<Json<SessionResource>> {
    let ip = input.request().ip();
    let user = logins::attempt(&auth, &input.login, &input.password, ip).await?;
    Ok(Json(user.into()))
}

pub async fn destroy(auth: Auth<User>) -> laravel::Result<NoContent> {
    auth.logout().await?;
    Ok(NoContent)
}
