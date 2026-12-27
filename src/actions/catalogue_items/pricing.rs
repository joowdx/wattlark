//! Which price a save sets. A product that is Not sold has none, and needs one to be sold (027).

use super::{ItemChanges, NewItem};
use crate::actions::add_on_sets::refused;
use crate::models::{CatalogueItem, ItemWays, SoldAs};
use crate::support::Money;

pub(super) fn of_new(new: &NewItem) -> laravel::Result<Option<Money>> {
    if new.way.sold == Some(SoldAs::NotSold) {
        return Ok(None);
    }
    new.price.map(Some).ok_or_else(missing)
}

/// The price to set with `changes`, when `previous` was the last one.
pub(super) async fn of_changes(
    item: &CatalogueItem,
    changes: &ItemChanges,
    previous: Option<i64>,
) -> laravel::Result<Option<Money>> {
    let before = ItemWays::of([item.id]).await?.now(item);
    if changes.way.sold.unwrap_or(before.sold) == SoldAs::NotSold {
        return Ok(None);
    }
    // A variant that is off can be without one until it is turned on.
    let off = item.family_id.is_some() && !changes.active.unwrap_or(item.active);
    let back = changes.active == Some(true) && !item.active;
    let needed = !before.is_sold() || (back && previous.is_none());
    if needed && !off && changes.price.is_none() {
        return Err(missing());
    }
    Ok(changes.price)
}

fn missing() -> laravel::Error {
    refused("price", "Type a price.")
}
