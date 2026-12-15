//! `GET /`: the last shop's status, else the first shop's, else adding a shop. Attendants use the
//! app (010 FR-023), so they get the `403` every owner screen gives them.

use laravel::prelude::*;
use laravel::str::Uuid;

use crate::http::handlers::{shop_statuses, shops};
use crate::http::middleware::NOT_FOR_ATTENDANTS;
use crate::models::{Shop, User};

/// The session key `HandleInertiaRequests` keeps the last shop opened under.
const LAST_SHOP: &str = "last_shop";

#[laravel::auth::page(home)]
pub async fn show(
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Redirect> {
    if user.is_attendant() {
        laravel::abort!(403, NOT_FOR_ATTENDANTS);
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
