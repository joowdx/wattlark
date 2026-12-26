//! What a sale takes from the shelf: no more than is on hand (010 FR-006). One that a tablet made
//! without the server is kept as it is, because the customer already has the goods.

use std::collections::HashMap;

use super::sale_pricing::Priced;
use super::{Made, Refusal};
use crate::models::{CatalogueItem, Shop, StockEntry};

/// The products that `line` takes, each with its units.
fn products(line: &Priced) -> impl Iterator<Item = (&CatalogueItem, i64)> {
    let itself = std::iter::once((&line.item, line.quantity));
    let parts = line.parts.iter();
    let parts = parts.map(|part| (&part.item, line.quantity * part.quantity));
    itself.chain(parts).filter(|(item, _)| item.kind.stocked())
}

/// Refuses a sale at the first line that has a product the shop does not have enough of. The same
/// product on several lines and in packages counts together.
pub(super) async fn check(shop: &Shop, lines: &[Priced], made: &Made) -> laravel::Result<()> {
    if made.waited() {
        return Ok(());
    }
    let mut taken = HashMap::new();
    for (item, units) in lines.iter().flat_map(products) {
        *taken.entry(item.id).or_insert(0) += units;
    }
    if taken.is_empty() {
        return Ok(());
    }
    let on_hand = StockEntry::on_hand_all(shop.id).await?;
    for (at, line) in lines.iter().enumerate() {
        for (item, _) in products(line) {
            let left = on_hand.get(&item.id).copied().unwrap_or(0);
            if taken[&item.id] > left {
                let field = format!("lines.{at}.item_id");
                return Err(Refusal::lacking("out_of_stock", field, said(item, left)));
            }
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
