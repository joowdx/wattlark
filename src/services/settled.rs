//! When nothing was left to do or to pay for a sale. What the shop keeps for the customer's sake is
//! erased [`KEPT_MS`] later (014 FR-020, 021 FR-018).

use std::collections::HashMap;

use laravel::str::Uuid;

use crate::models::{LaterPayment, Order, Payment, Sale, VoidHistory};
use crate::services::order_states::{self, OrderState};

pub const KEPT_MS: i64 = 30 * 86_400_000;

/// The time of each of `sales` that is settled: with an order, when it was released and paid, or left
/// the queue by a void; without one, when it was made, or when it was voided.
pub async fn since(sales: &[Uuid]) -> laravel::Result<HashMap<Uuid, i64>> {
    let orders = Order::query().filter(Order::sale_id.is_in(sales.iter().copied()));
    let states = order_states::of(orders.get().await?).await?;
    let paid = LaterPayment::counted(states.iter().map(|s| s.sale.id)).await?;
    let ordered = states.iter().map(|s| (s.sale.id, of_order(s, &paid)));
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

fn of_order(state: &OrderState, paid: &HashMap<Uuid, LaterPayment>) -> Option<i64> {
    let left_ms = state.left_ms()?;
    if let Some(voided_ms) = state.voided_ms {
        return Some(left_ms.max(voided_ms));
    }
    if state.sale.payment != Payment::Later {
        return Some(left_ms);
    }
    Some(left_ms.max(paid.get(&state.sale.id)?.ts_ms))
}
