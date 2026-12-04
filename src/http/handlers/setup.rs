//! First run (005 AS1-1, AS1-2): the owner account, made on the server machine only. From the
//! LAN the page explains that and shows no form; once an owner exists the routes send to sign-in
//! (`setup_pending`).

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::setup;
use crate::http::handlers::home;
use crate::http::requests::setup::StoreOwner;
use crate::models::User;
use crate::services::{Clock, Secret};

pub async fn show(request: Request) -> Page {
    let loopback = request.ip().is_loopback();
    inertia::render("Setup", props! { loopback })
}

pub async fn store(
    auth: Auth<User>,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StoreOwner>,
) -> laravel::Result<Redirect> {
    let user =
        setup::create_owner(input.username, Secret::new(input.password), clock.wall_ms()).await?;
    auth.login(&user).await?;
    Ok(Redirect::route(home::show, ()))
}
