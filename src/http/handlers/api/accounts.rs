use laravel::http::Created;
use laravel::prelude::*;

use crate::actions::accounts::{self, NewAccount};
use crate::http::resources::AccountResource;
use crate::models::{Account, Shop, User};
use crate::services::{Clock, Drivers, Secret, SecretBox};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreAccount {
    #[validate(required)]
    pub vendor: String,
    #[validate(required, max_length(254))]
    pub username: String,
    #[validate(required)]
    pub password: String,
}

pub async fn index(
    _: Authenticated<User>,
    shop: Shop,
) -> laravel::Result<Json<Vec<AccountResource>>> {
    let accounts = Account::query()
        .filter(Account::shop_id.eq(shop.id))
        .order_by(Account::username)
        .get()
        .await?;
    Ok(Json(accounts.into_iter().map(Into::into).collect()))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    shop: Shop,
    drivers: Inject<Drivers>,
    secrets: Inject<SecretBox>,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StoreAccount>,
) -> laravel::Result<Created<AccountResource>> {
    let new = NewAccount {
        vendor: input.vendor,
        username: input.username,
        password: Secret::new(input.password),
    };
    new.check_vendor(&drivers)?;
    let account = accounts::create(user.id, shop.id, new, &secrets, clock.wall_ms()).await?;
    Ok(Created(account.into()))
}
