//! The owner records stock in, a write-off or a count from the browser (010 AS4-1, AS5-3).

use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::actions::stock;
use crate::http::handlers::stock::index;
use crate::http::requests::stock_entries::StoreStockEntries;
use crate::models::{Shop, User};
use crate::support::now_ms;

pub async fn store(
    Authenticated(owner): Authenticated<User>,
    shop: Shop,
    Valid(input): Valid<StoreStockEntries>,
) -> laravel::Result<Redirect> {
    let recorded = stock::record(&owner, &shop, input.into(), None, now_ms()).await?;
    if !recorded.repeated {
        inertia::flash("success", "Stock saved.")?;
    }
    Ok(redirect!(index, shop.id))
}
