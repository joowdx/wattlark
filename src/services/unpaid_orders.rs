//! The orders nobody has paid, those already released too (014 FR-036).

use laravel::db;
use laravel::str::Uuid;

use crate::models::Order;
use crate::services::order_states::{self, OrderState};

/// Those of `shop`, the oldest first.
pub async fn of(shop: Uuid) -> laravel::Result<Vec<OrderState>> {
    order_states::of(owing(shop).await?).await
}

/// How many `shop` has.
pub async fn count(shop: Uuid) -> laravel::Result<usize> {
    Ok(owing(shop).await?.len())
}

async fn owing(shop: Uuid) -> laravel::Result<Vec<Order>> {
    db::query!(
        "SELECT o.* FROM orders o JOIN sales f ON f.id = o.sale_id
         WHERE o.shop_id = {shop} AND EXISTS (
             SELECT 1 FROM sales s
             WHERE s.payment = 'later'
               AND (s.id = o.sale_id
                    OR s.id IN (SELECT a.sale_id FROM order_additions a WHERE a.order_id = o.id))
               AND NOT EXISTS (SELECT 1 FROM later_payments p
                               WHERE p.sale_id = s.id AND NOT EXISTS (
                                   SELECT 1 FROM payment_undo_requests r
                                   JOIN payment_undo_decisions d ON d.request_id = r.id
                                   WHERE r.payment_id = COALESCE(p.with_id, p.id)
                                     AND d.outcome = 'approve'))
               AND NOT EXISTS (SELECT 1 FROM void_requests v
                               JOIN void_decisions d ON d.request_id = v.id
                               WHERE v.sale_id = s.id AND d.outcome = 'approve'))
         ORDER BY f.ts_ms, o.number"
    )
    .select_as()
    .await
}
