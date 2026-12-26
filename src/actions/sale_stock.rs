//! What a sale takes from the shelf: no more than is on hand (010 FR-006). One that a tablet made
//! without the server is kept as it is, because the customer already has the goods.

use std::collections::HashMap;

use super::sale_add_ons::PricedAddOn;
use super::sale_pricing::Priced;
use super::{Made, Refusal};
use crate::models::{CatalogueItem, Shop, StockEntry};

/// Units of an item that a sale takes, and where it was sent.
pub(super) struct Takes<'a> {
    field: String,
    item: &'a CatalogueItem,
    units: i64,
}

/// What `lines` take: the items themselves, the parts of packages and the add-ons.
pub(super) fn of_lines(lines: &[Priced]) -> Vec<Takes<'_>> {
    let mut takes = Vec::with_capacity(lines.len());
    for (at, line) in lines.iter().enumerate() {
        let of_line = |item, units| Takes {
            field: format!("lines.{at}.item_id"),
            item,
            units,
        };
        takes.push(of_line(&line.item, line.quantity));
        let parts = line.parts.iter();
        takes.extend(parts.map(|part| of_line(&part.item, line.quantity * part.quantity)));
        takes.extend(of_add_ons(&format!("lines.{at}.add_ons"), &line.add_ons));
    }
    takes
}

/// What `add_ons` take, which were sent in `field`.
pub(super) fn of_add_ons<'a>(
    field: &str,
    add_ons: &'a [PricedAddOn],
) -> impl Iterator<Item = Takes<'a>> {
    add_ons.iter().enumerate().map(move |(at, add_on)| Takes {
        field: format!("{field}.{at}.item_id"),
        item: &add_on.item,
        units: add_on.quantity,
    })
}

/// Refuses a sale at the first place that takes a product the shop does not have enough of. The same
/// product on several lines, in packages and as an add-on counts together.
pub(super) async fn check(shop: &Shop, takes: &[Takes<'_>], made: &Made) -> laravel::Result<()> {
    if made.waited() {
        return Ok(());
    }
    let products = || takes.iter().filter(|t| t.item.kind.stocked());
    let mut taken = HashMap::new();
    for take in products() {
        *taken.entry(take.item.id).or_insert(0) += take.units;
    }
    if taken.is_empty() {
        return Ok(());
    }
    let on_hand = StockEntry::on_hand_all(shop.id).await?;
    for Takes { field, item, .. } in products() {
        let left = on_hand.get(&item.id).copied().unwrap_or(0);
        if taken[&item.id] > left {
            return Err(Refusal::lacking(
                "out_of_stock",
                field.clone(),
                said(item, left),
            ));
        }
    }
    Ok(())
}

fn said(item: &CatalogueItem, left: i64) -> String {
    match left {
        ..=0 => format!("No {} left.", item.name),
        _ => format!("Only {left} {} left.", item.name),
    }
}
