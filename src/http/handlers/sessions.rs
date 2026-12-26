//! Signing in and out (005 US6). A failed sign-in says the same for a wrong login or a wrong
//! password; after five in a minute from one address it says to wait. Until the owner exists the
//! routes lead to setup (`setup_done`).

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::{logins, throttled_as_refusal};
use crate::http::handlers::home;
use crate::http::requests::sessions::StoreSession;
use crate::http::resources::SignInShop;
use crate::models::User;

#[laravel::auth::page(login)]
pub async fn create() -> laravel::Result<Page> {
    let shop = SignInShop::only().await?;
    Ok(inertia::render("Login", props! { shop }))
}

pub async fn store(
    auth: Auth<User>,
    input: ValidRequest<StoreSession>,
) -> laravel::Result<Redirect> {
    let ip = input.request().ip();
    logins::attempt(&auth, &input.username, &input.password, ip)
        .await
        .map_err(throttled_as_refusal)?;
    Ok(Redirect::intended(home::show, ()))
}

pub async fn destroy(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;
    Ok(Redirect::route(create, ()))
}
