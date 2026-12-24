use laravel::str::Uuid;
use serde::Serialize;

use super::OrderRow;
use crate::models::{Shop, User};
use crate::services::order_states::OrderState;
use crate::services::queue_view::QueueView;

/// An order nobody has paid, for the owner's list (014 FR-036).
#[derive(Debug, Serialize)]
pub struct UnpaidRow {
    #[serde(flatten)]
    pub order: OrderRow,
    pub sold_by: String,
}

impl UnpaidRow {
    pub async fn many(shop: &Shop, orders: Vec<OrderState>) -> laravel::Result<Vec<Self>> {
        let sellers: Vec<Uuid> = orders.iter().map(|o| o.sale.recorded_by).collect();
        let names = User::names(sellers.iter().copied()).await?;
        let rows = OrderRow::many(shop, &QueueView::beside(orders)).await?;
        let sold_by = |id| names.get(&id).cloned().unwrap_or_default();
        let rows = rows.into_iter().zip(sellers);
        Ok(rows
            .map(|(order, seller)| Self {
                order,
                sold_by: sold_by(seller),
            })
            .collect())
    }
}
