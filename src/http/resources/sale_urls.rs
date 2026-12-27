//! The page of the owner's site that has the whole of a sale: its order, its shift, or the day at the
//! counter (026).

use std::collections::HashMap;

use laravel::str::Uuid;

use crate::models::{Order, Sale, Shop};
use crate::services::shift_places;
use crate::support::shop_time;

/// SQLite takes 32,766 values in one query, and a product can be used in more sales than that.
const AT_ONCE: usize = 10_000;

/// By sale, those of `ids`.
pub(super) async fn of(ids: Vec<Uuid>, shop: &Shop) -> laravel::Result<HashMap<Uuid, String>> {
    let mut urls = HashMap::new();
    for ids in ids.chunks(AT_ONCE) {
        let ids = || ids.iter().copied();
        let sales = Sale::query().filter(Sale::id.is_in(ids()));
        let orders = Order::with_sales(ids()).await?;
        urls.extend(of_sales(&sales.get().await?, &orders, shop).await?);
    }
    Ok(urls)
}

/// By sale, those of `sales`, of which `orders` has the orders.
pub(super) async fn of_sales(
    sales: &[Sale],
    orders: &HashMap<Uuid, Order>,
    shop: &Shop,
) -> laravel::Result<HashMap<Uuid, String>> {
    // Only an order has a page of its own, wherever it counts.
    let plain = sales.iter().filter(|s| !orders.contains_key(&s.id));
    let placed = shift_places::place(plain.cloned().collect(), &[]).await?;
    let shifts: HashMap<Uuid, Option<Uuid>> = placed
        .iter()
        .map(|p| (p.sale.id, p.sale.shift_id))
        .collect();
    let url = |sale: &Sale| -> laravel::Result<String> {
        let shift = shifts.get(&sale.id).copied().flatten();
        Ok(match (orders.get(&sale.id), shift) {
            (Some(order), _) => format!("/orders/{}", order.id),
            (None, Some(shift)) => format!("/shifts/{shift}"),
            (None, None) => {
                let day = shop_time::local_text(sale.ts_ms, &shop.time_zone)?;
                let day = day.get(..10).unwrap_or_default();
                format!("/shops/{}/counter/{day}", shop.id)
            }
        })
    };
    let urls = sales.iter().map(|sale| Ok((sale.id, url(sale)?)));
    urls.collect()
}
