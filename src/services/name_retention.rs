//! Daily deletion of customers' names (014 FR-020, data-model.md "Names to delete"): 30 days after
//! the order was released and paid, or left the queue by a void. The order stays without it.

use std::collections::HashMap;

use laravel::str::Uuid;

use crate::models::{HeldName, LaterPayment, Order, OrderName, Payment, PhoneRecord};
use crate::services::order_states::{self, OrderState};

const KEPT_MS: i64 = 30 * 86_400_000;

/// Deletes every name whose time is over; returns how many.
pub async fn run(now_ms: i64) -> laravel::Result<u64> {
    let over_ms = now_ms - KEPT_MS;
    Ok(of_orders(over_ms).await? + of_held_records(over_ms).await?)
}

async fn of_orders(over_ms: i64) -> laravel::Result<u64> {
    let named = OrderName::query().get().await?;
    let orders = Order::query().filter(Order::id.is_in(named.into_iter().map(|n| n.order_id)));
    let states = order_states::of(orders.get().await?).await?;
    let paid = LaterPayment::counted(states.iter().map(|s| s.sale.id)).await?;
    let over = states
        .iter()
        .filter(|s| settled_ms(s, &paid).is_some_and(|ms| ms <= over_ms));
    OrderName::query()
        .filter(OrderName::order_id.is_in(over.map(|s| s.order.id)))
        .delete()
        .await
}

/// When nothing was left to do or to pay for an order; None while something is.
fn settled_ms(state: &OrderState, paid: &HashMap<Uuid, LaterPayment>) -> Option<i64> {
    let left_ms = state.left_ms()?;
    if state.voided_ms.is_some() || state.sale.payment != Payment::Later {
        return Some(left_ms);
    }
    Some(left_ms.max(paid.get(&state.sale.id)?.ts_ms))
}

/// The names of held records nobody decided about; a decision deletes the name itself.
async fn of_held_records(over_ms: i64) -> laravel::Result<u64> {
    let records = PhoneRecord::query().filter(PhoneRecord::arrived_ms.le(over_ms));
    let held = HeldName::query().get().await?;
    let over = records.filter(PhoneRecord::id.is_in(held.into_iter().map(|h| h.record_id)));
    let over = over.get().await?.into_iter().map(|r| r.id);
    HeldName::query()
        .filter(HeldName::record_id.is_in(over))
        .delete()
        .await
}
