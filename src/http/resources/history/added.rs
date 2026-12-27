//! What a sale added to an order, in the change history (024 US8).

use std::collections::HashMap;

use laravel::str::Uuid;
use serde_json::{Map, Value};

use super::counted;
use crate::actions::sale_photos::name_of_taken_with;
use crate::models::package_part::listed;
use crate::models::{AuditEntry, Order, OrderAddition, SoldItem};
use crate::support::Money;

/// What says it in the entry, together.
const TOLD: [&str; 4] = ["order", "add_ons", "lines", "total_minor"];

/// `Added to order 33: Sole Unyellowing with Deep Cleaning 2`, by the sales of `entries` that added to an
/// order.
pub(super) async fn in_words(entries: &[AuditEntry]) -> laravel::Result<HashMap<Uuid, String>> {
    let of_sales = entries.iter().filter(|e| e.entity == "sale");
    let added = OrderAddition::of_sales(of_sales.map(|e| e.entity_id)).await?;
    if added.is_empty() {
        return Ok(HashMap::new());
    }
    let orders = Order::query().filter(Order::id.is_in(added.iter().map(|a| a.order_id)));
    let orders = orders.get().await?.into_iter().map(|o| (o.id, o));
    let orders: HashMap<Uuid, Order> = orders.collect();
    let sales = orders.values().map(|o| o.sale_id);
    let sold = SoldItem::of_sales(sales.chain(added.iter().map(|a| a.sale_id))).await?;
    let words = |addition: &OrderAddition| {
        let order = orders.get(&addition.order_id)?;
        let bought = sold.get(&order.sale_id)?;
        let what = sold.get(&addition.sale_id)?.iter().filter_map(|add_on| {
            let with = name_of_taken_with(bought, add_on)?;
            Some(format!(
                "{} with {with}",
                counted(&add_on.name, add_on.quantity)
            ))
        });
        let what: Vec<String> = what.collect();
        let what: Vec<&str> = what.iter().map(String::as_str).collect();
        let what = listed(&what, "and");
        Some((
            addition.sale_id,
            format!("Added to order {}: {what}", order.number),
        ))
    };
    Ok(added.iter().filter_map(words).collect())
}

/// `words` with the amount in `data`, which then has only what they do not say.
pub(super) fn told(words: &str, data: &mut Map<String, Value>, currency: &str) -> Option<String> {
    let total = data.get("total_minor")?.as_i64()?;
    data.get("order").filter(|order| !order.is_null())?;
    data.retain(|key, _| !TOLD.contains(&key.as_str()));
    Some(format!("{words}, {}", Money(total).format(currency)))
}
