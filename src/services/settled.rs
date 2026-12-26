//! When nothing was left to do or to pay for a sale. What the shop keeps for the customer's sake is
//! erased [`KEPT_MS`] later (014 FR-020, 021 FR-018).

use std::collections::HashMap;

use laravel::str::Uuid;

use crate::models::{LaterPayment, Order, Payment, Sale, VoidHistory};
use crate::services::order_states::{self, OrderState};

pub const KEPT_MS: i64 = 30 * 86_400_000;

/// The time of each of `sales` that is settled: with an order, when that was released and all its sales
/// were paid, or it left the queue by a void; without one, when it was made, or when it was voided.
pub async fn since(sales: &[Uuid]) -> laravel::Result<HashMap<Uuid, i64>> {
    let orders = Order::with_sales(sales.iter().copied()).await?;
    let mut each: HashMap<Uuid, Order> = HashMap::new();
    each.extend(orders.values().map(|o| (o.id, o.clone())));
    let states = order_states::of(each.into_values().collect()).await?;
    let paid = LaterPayment::counted(states.iter().flat_map(sales_of)).await?;
    let settled: HashMap<Uuid, Option<i64>> = states
        .iter()
        .map(|s| (s.order.id, of_order(s, &paid)))
        .collect();
    let ordered = orders.into_iter();
    let ordered = ordered.map(|(sale, o)| (sale, settled.get(&o.id).copied().flatten()));
    let ordered: HashMap<Uuid, Option<i64>> = ordered.collect();

    let others = sales.iter().filter(|id| !ordered.contains_key(id));
    let others = Sale::query().filter(Sale::id.is_in(others.copied()));
    let others = others.get().await?;
    let ids: Vec<Uuid> = others.iter().map(|s| s.id).collect();
    let voids = VoidHistory::of(&ids).await?;
    let voided_ms = |id| voids.get(id).and_then(VoidHistory::approved_ms);
    let others = others
        .iter()
        .map(|s| (s.id, voided_ms(&s.id).unwrap_or(s.ts_ms)));

    let ordered = ordered.into_iter().filter_map(|(id, ms)| Some((id, ms?)));
    Ok(ordered.chain(others).collect())
}

fn sales_of(state: &OrderState) -> impl Iterator<Item = Uuid> {
    let added = state.added.iter().map(|a| a.sale.id);
    [state.sale.id].into_iter().chain(added)
}

/// When it left the queue, and the last of its sales was paid or voided.
fn of_order(state: &OrderState, paid: &HashMap<Uuid, LaterPayment>) -> Option<i64> {
    let first = (&state.sale, state.voided_ms);
    let added = state.added.iter().map(|a| (&a.sale, a.voided_ms));
    let mut last = state.left_ms()?;
    for (sale, voided_ms) in [first].into_iter().chain(added) {
        let done = match voided_ms {
            Some(ms) => ms,
            None if sale.payment == Payment::Later => paid.get(&sale.id)?.ts_ms,
            None => sale.ts_ms,
        };
        last = last.max(done);
    }
    Some(last)
}
