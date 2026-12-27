//! What a payment was for: its sale, in a few words and with the page that has the whole of it (026).

use std::collections::HashMap;

use laravel::str::Uuid;

use super::sale_urls;
use crate::models::{Order, OrderAddition, Sale, SaleAddOn, SaleLine, SaleName, Shop};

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
        let orders = Order::with_sales(ids).await?;
        // What was sold and the customer are those of the whole order, whichever of its sales was paid.
        let first = |sale: &Sale| orders.get(&sale.id).map_or(sale.id, |o| o.sale_id);
        let firsts: Vec<Uuid> = sales.iter().map(first).collect();
        let sold = sold(&firsts, &orders).await?;
        let customers = SaleName::of(firsts).await?;
        let mut urls = sale_urls::of_sales(&sales, &orders, shop).await?;
        let about = |sale: Sale| {
            let sold = sold.get(&first(&sale)).cloned();
            let sold = sold.unwrap_or_else(|| "Sale".into());
            let order = orders.get(&sale.id);
            let customer = customers.get(&first(&sale));
            let name = match (order, customer) {
                (Some(order), Some(customer)) => format!("Order {}, {customer}", order.number),
                (Some(order), None) => format!("Order {}", order.number),
                (None, Some(customer)) => customer.clone(),
                (None, None) => sold.clone(),
            };
            let url = urls.remove(&sale.id).unwrap_or_default();
            let about = Self {
                name,
                sold,
                url,
                sale,
            };
            (about.sale.id, about)
        };
        Ok(sales.into_iter().map(about).collect())
    }
}

/// By sale: `1 × Standard Wash, 2 × Soap`, with the add-ons that it or a later sale of its order took.
async fn sold(
    sales: &[Uuid],
    orders: &HashMap<Uuid, Order>,
) -> laravel::Result<HashMap<Uuid, String>> {
    let lines = SaleLine::query()
        .filter(SaleLine::sale_id.is_in(sales.iter().copied()))
        .order_by(SaleLine::line_no)
        .get()
        .await?;
    let added = OrderAddition::of_orders(orders.values().map(|o| o.id)).await?;
    let paying = added.iter().map(|a| a.sale_id).chain(sales.iter().copied());
    let mut add_ons = SaleAddOn::by_line(SaleAddOn::of(paying).await?);
    let mut sold: HashMap<Uuid, Vec<(String, i64)>> = HashMap::new();
    let mut taken: HashMap<Uuid, Vec<(String, i64)>> = HashMap::new();
    for line in lines {
        let with_it = add_ons.remove(&line.id).unwrap_or_default();
        let with_it = with_it.into_iter().map(|a| (a.item_name, a.quantity));
        taken.entry(line.sale_id).or_default().extend(with_it);
        let bought = sold.entry(line.sale_id).or_default();
        bought.push((line.item_name, line.quantity));
    }
    let words = |(sale, mut bought): (Uuid, Vec<(String, i64)>)| {
        bought.extend(added_up(taken.remove(&sale).unwrap_or_default()));
        let text = |(name, quantity)| format!("{quantity} × {name}");
        let words: Vec<String> = bought.into_iter().map(text).collect();
        (sale, words.join(", "))
    };
    Ok(sold.into_iter().map(words).collect())
}

/// The same add-on of several items is told once.
fn added_up(add_ons: Vec<(String, i64)>) -> Vec<(String, i64)> {
    let mut sums: Vec<(String, i64)> = Vec::new();
    for (name, quantity) in add_ons {
        match sums.iter_mut().find(|(known, _)| *known == name) {
            Some((_, sum)) => *sum += quantity,
            None => sums.push((name, quantity)),
        }
    }
    sums
}
