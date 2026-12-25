//! Adds a vendor account to a shop (005 AS1-5); the Meters page lists them. The password is never a
//! prop, flash or old input.

use laravel::inertia;
use laravel::prelude::*;

use crate::actions::accounts::{self, NewAccount};
use crate::http::handlers::api::accounts::StoreAccount;
use crate::http::handlers::meters;
use crate::models::{Shop, User};
use crate::services::{Clock, Drivers, Secret, SecretBox};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    shop: Shop,
    drivers: Inject<Drivers>,
    secrets: Inject<SecretBox>,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StoreAccount>,
) -> laravel::Result<Redirect> {
    let new = NewAccount {
        vendor: input.vendor,
        username: input.username,
        password: Secret::new(input.password),
    };
    new.check_vendor(&drivers)?;
    let account = accounts::create(user.id, shop.id, new, &secrets, clock.wall_ms()).await?;
    inertia::flash("success", format!("Account {} added.", account.username))?;
    Ok(redirect!(meters::index, shop.id))
}
