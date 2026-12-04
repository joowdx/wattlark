//! First run (005 AS1-1, AS1-2): the owner account, made on the server machine only. From the
//! LAN the page explains that and shows no form; once an owner exists it sends to sign-in.

use laravel::auth::Auth;
use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::actions::{Refusal, setup};
use crate::http::handlers::{home, sessions};
use crate::models::User;
use crate::services::{Clock, Secret};

/// Login 3–64 characters, password at least 10, typed twice (compat.md §4).
#[laravel::input]
#[validate(anyone)]
pub struct NewOwner {
    #[validate(required, min_length(3), max_length(64))]
    pub login: String,
    #[validate(required, min_length(10))]
    pub password: String,
    #[serde(default)]
    pub password_confirmation: String,
}

pub async fn show(request: Request) -> laravel::Result<Response> {
    if User::query().exists().await? {
        return Ok(Redirect::route(sessions::create, ()).into_response());
    }
    let loopback = request.ip().is_loopback();
    Ok(inertia::render("Setup", props! { loopback }).into_response())
}

pub async fn store(
    auth: Auth<User>,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<NewOwner>,
) -> laravel::Result<Redirect> {
    if User::query().exists().await? {
        return Ok(Redirect::route(sessions::create, ()));
    }
    // A refusal rather than a `confirmed` rule, so the form also gets `_code` as in 005.
    if input.password != input.password_confirmation {
        return Err(Refusal::invalid(
            "password_confirmation",
            "The two passwords do not match.",
        ));
    }
    let user =
        setup::create_owner(input.login, Secret::new(input.password), clock.wall_ms()).await?;
    auth.login(&user).await?;
    Ok(Redirect::route(home::show, ()))
}
