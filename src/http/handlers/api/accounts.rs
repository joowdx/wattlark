use laravel::prelude::*;

use crate::http::resources::AccountResource;
use crate::models::{Account, Shop, User};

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
