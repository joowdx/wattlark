//! First run (005 AS1-1, 023 US1): the owner account, made from any machine with the code from the
//! server's output. Once an owner exists the routes lead to sign-in (`setup_pending`).

use laravel::auth::Auth;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::setup;
use crate::http::handlers::home;
use crate::http::requests::setup::StoreOwner;
use crate::models::User;
use crate::services::{Clock, Secret, SetupCode};

pub async fn show() -> Page {
    inertia::render("Setup", ())
}

pub async fn store(
    auth: Auth<User>,
    clock: Inject<dyn Clock>,
    codes: Inject<SetupCode>,
    input: ValidRequest<StoreOwner>,
) -> laravel::Result<Redirect> {
    let user = setup::complete(
        &codes,
        input.setup_code.as_deref(),
        input.username.clone(),
        Secret::new(input.password.clone()),
        input.request().ip(),
        clock.wall_ms(),
    )
    .await?;
    auth.login(&user).await?;
    Ok(Redirect::route(home::show, ()))
}
