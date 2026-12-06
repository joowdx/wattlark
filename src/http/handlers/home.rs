//! `GET /`: an attendant's counter; for the owner, the last shop's status, else the first shop's, else adding a shop.

use laravel::prelude::*;
use laravel::str::Uuid;

use crate::http::handlers::{counters, shop_statuses, shops};
use crate::models::{Shop, User};

/// The session key `HandleInertiaRequests` keeps the last shop opened under.
const LAST_SHOP: &str = "last_shop";

#[laravel::auth::page(home)]
pub async fn show(
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Redirect> {
    if let Some(shop) = user.shop_id.filter(|_| user.is_attendant()) {
        return Ok(Redirect::route(counters::show, shop));
    }
    let all = Shop::query()
        .order_by(Shop::created_ms)
        .order_by(Shop::name)
        .get()
        .await?;
    let last = request
        .session()
        .ok()
        .and_then(|session| session.get::<Uuid>(LAST_SHOP));
    let shop = last
        .and_then(|id| all.iter().find(|shop| shop.id == id))
        .or(all.first());
    Ok(match shop {
        Some(shop) => Redirect::route(shop_statuses::show, shop.id),
        None => Redirect::route(shops::create, ()),
    })
}
