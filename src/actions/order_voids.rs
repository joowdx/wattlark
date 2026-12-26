//! A void of an order's first sale takes along what was added to the order later (024 research R10).

use laravel::str::Uuid;

use super::{Made, void_decisions, void_requests};
use crate::models::{
    Order, Outcome, Sale, SaleState, User, VoidDecision, VoidHistory, VoidRequest,
};

/// Voids the extra sales that still count, for who asked about the first and with the same reason,
/// inside the caller's transaction. A request that waits for one of them is answered with it.
pub(super) async fn take_extras_along(
    actor: &User,
    first: &VoidRequest,
    decision: &VoidDecision,
) -> laravel::Result<()> {
    let Some(order) = Order::of_sale(first.sale_id).await? else {
        return Ok(());
    };
    for (sale, waiting) in live_extras(&order).await? {
        let request = match waiting {
            Some(request) => request,
            None => {
                let made = Made::at(decision.ts_ms);
                let (reason, by) = (&first.reason, first.requested_by);
                void_requests::store(&sale, reason, by, None, &made).await?
            }
        };
        let (approve, note) = (Outcome::Approve, decision.note.clone());
        void_decisions::answer(actor, &request, approve, note, decision.ts_ms).await?;
    }
    Ok(())
}

/// Each extra sale that is not voided, with the request that waits for it.
async fn live_extras(order: &Order) -> laravel::Result<Vec<(Sale, Option<VoidRequest>)>> {
    let ids = order.sales().await?;
    let extras: Vec<Uuid> = ids.into_iter().filter(|id| *id != order.sale_id).collect();
    let mut voids = VoidHistory::of(&extras).await?;
    let mut sales = Sale::query().filter(Sale::id.is_in(extras)).get().await?;
    sales.sort_by_key(|sale| (sale.ts_ms, sale.arrived_ms, sale.id));
    let live = sales.into_iter().filter_map(|sale| {
        let voids = voids.remove(&sale.id).unwrap_or_default();
        match voids.state() {
            SaleState::Voided => None,
            SaleState::VoidPending => Some((sale, voids.0.into_iter().next().map(|(r, _)| r))),
            _ => Some((sale, None)),
        }
    });
    Ok(live.collect())
}
