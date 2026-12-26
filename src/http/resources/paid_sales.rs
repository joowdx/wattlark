//! What a payment was for: its sale, in a few words and with the page that has the whole of it (026).

use std::collections::HashMap;

use laravel::str::Uuid;

use super::sales::OrderRef;
use crate::models::{Sale, SaleLine, SaleName, Shop};
use crate::services::shift_places;
use crate::support::shop_time;

pub(super) struct PaidSale {
    pub sale: Sale,
    /// The order and its customer, or what was sold.
    pub name: String,
    pub sold: String,
    /// The page that has the whole sale.
    pub url: String,
}

impl PaidSale {
    /// By sale, those of `ids`.
    pub(super) async fn of(ids: Vec<Uuid>, shop: &Shop) -> laravel::Result<HashMap<Uuid, Self>> {
        let sales = Sale::query()
            .filter(Sale::id.is_in(ids.clone()))
            .get()
            .await?;
        let mut sold = sold(&ids).await?;
        let orders = OrderRef::of_sales(&ids).await?;
        let customers = SaleName::of(ids).await?;
        // Only an order has a page of its own, wherever it counts.
        let plain = sales.iter().filter(|s| !orders.contains_key(&s.id));
        let placed = shift_places::place(plain.cloned().collect(), &[]).await?;
        let shifts: HashMap<Uuid, Option<Uuid>> = placed
            .iter()
            .map(|p| (p.sale.id, p.sale.shift_id))
            .collect();
        let about = |sale: Sale| {
            let sold = sold.remove(&sale.id).unwrap_or_else(|| "Sale".into());
            let order = orders.get(&sale.id);
            let customer = customers.get(&sale.id);
            let name = match (order, customer) {
                (Some(order), Some(customer)) => format!("Order {}, {customer}", order.number),
                (Some(order), None) => format!("Order {}", order.number),
                (None, Some(customer)) => customer.clone(),
                (None, None) => sold.clone(),
            };
            let shift = shifts.get(&sale.id).copied().flatten();
            let url = match (order, shift) {
                (Some(order), _) => format!("/orders/{}", order.id),
                (None, Some(shift)) => format!("/shifts/{shift}"),
                (None, None) => {
                    let day = shop_time::local_text(sale.ts_ms, &shop.time_zone)?;
                    let day = day.get(..10).unwrap_or_default();
                    format!("/shops/{}/counter/{day}", shop.id)
                }
            };
            let about = Self {
                name,
                sold,
                url,
                sale,
            };
            Ok((about.sale.id, about))
        };
        sales.into_iter().map(about).collect()
    }
}

/// By sale: `1 × Standard Wash, 2 × Soap`.
async fn sold(sales: &[Uuid]) -> laravel::Result<HashMap<Uuid, String>> {
    let lines = SaleLine::query()
        .filter(SaleLine::sale_id.is_in(sales.iter().copied()))
        .order_by(SaleLine::line_no)
        .get()
        .await?;
    let mut sold: HashMap<Uuid, Vec<String>> = HashMap::new();
    for line in lines {
        let text = format!("{} × {}", line.quantity, line.item_name);
        sold.entry(line.sale_id).or_default().push(text);
    }
    Ok(sold.into_iter().map(|(id, l)| (id, l.join(", "))).collect())
}
