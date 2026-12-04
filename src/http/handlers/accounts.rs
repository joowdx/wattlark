//! Vendor accounts of a shop (005 AS1-5): list and add one. The password is never a prop, flash
//! or old input.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::accounts::{self, NewAccount};
use crate::http::handlers::api::accounts::StoreAccount;
use crate::http::resources::AccountResource;
use crate::models::{Account, Shop, User, Vendor};
use crate::services::{Clock, Secret, SecretBox};

pub async fn index(_: Authenticated<User>, shop: Shop) -> laravel::Result<Page> {
    let accounts: Vec<AccountResource> = Account::query()
        .filter(Account::shop_id.eq(shop.id))
        .order_by(Account::username)
        .get()
        .await?
        .into_iter()
        .map(Into::into)
        .collect();
    Ok(inertia::render(
        "Accounts",
        props! {
            accounts,
            vendors => [Vendor::Tplink],
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    shop: Shop,
    secrets: Inject<SecretBox>,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StoreAccount>,
) -> laravel::Result<Redirect> {
    let new = NewAccount {
        vendor: input.vendor,
        username: input.username,
        password: Secret::new(input.password),
    };
    let account = accounts::create(user.id, shop.id, new, &secrets, clock.wall_ms()).await?;
    inertia::flash("success", format!("Account {} added.", account.username))?;
    Ok(redirect!(index, shop.id))
}
