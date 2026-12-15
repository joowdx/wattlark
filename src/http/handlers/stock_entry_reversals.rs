//! The owner puts back a wrong stock entry (010 AS4-3, FR-010): the entry stays, a reversal
//! entry cancels it.

use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::actions::stock;
use crate::http::handlers::stock::show;
use crate::http::requests::stock_entries::StoreStockReversal;
use crate::models::{StockEntry, StockEntryPolicy, User};
use crate::support::now_ms;

pub async fn store(
    Authenticated(owner): Authenticated<User>,
    stock_entry: StockEntry,
    Valid(input): Valid<StoreStockReversal>,
) -> laravel::Result<Redirect> {
    if !StockEntryPolicy::reverse(&owner, &stock_entry).allowed() {
        return Err(laravel::abort(404));
    }
    stock::reverse(&owner, &stock_entry, &input.note, now_ms()).await?;
    inertia::flash("success", "Entry reversed.")?;
    Ok(redirect!(show, stock_entry.item_id))
}
