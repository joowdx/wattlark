//! Signing in and out (005 US6). A failed sign-in says the same for a wrong login or a wrong
//! password; after five in a minute from one address it says to wait.

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::http::StatusCode;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::{Refusal, logins};
use crate::http::handlers::{home, setup};
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct NewSession {
    #[validate(required)]
    pub login: String,
    #[validate(required)]
    pub password: Password,
}

#[laravel::auth::page(login)]
pub async fn create() -> laravel::Result<Response> {
    if !User::query().exists().await? {
        return Ok(Redirect::route(setup::show, ()).into_response());
    }
    Ok(inertia::render("Login", props! {}).into_response())
}

pub async fn store(auth: Auth<User>, input: ValidRequest<NewSession>) -> laravel::Result<Redirect> {
    if !User::query().exists().await? {
        return Ok(Redirect::route(setup::show, ()));
    }
    let ip = input.request().ip();
    logins::attempt(&auth, &input.login, &input.password, ip)
        .await
        .map_err(throttled_as_refusal)?;
    Ok(Redirect::intended(home::show, ()))
}

pub async fn destroy(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;
    Ok(Redirect::route(create, ()))
}

/// The throttle's `429` goes back to the form with its code, like any other refusal.
fn throttled_as_refusal(error: laravel::Error) -> laravel::Error {
    if error.status() != StatusCode::TOO_MANY_REQUESTS {
        return error;
    }
    Refusal::error(
        StatusCode::TOO_MANY_REQUESTS,
        "rate_limited",
        None,
        "too many attempts",
    )
}
