use std::collections::HashSet;

use laravel::model::model;
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

/// Why the owner should look at a sale that was added to an order: it came after the order changed.
/// The first one that holds is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AdditionReason {
    /// The order's first sale was voided.
    Voided,
    Released,
    /// The single item already had the add-on, of which it can have only one.
    Repeated,
}

/// A sale that adds to an order that is not the order's first (024 research R6).
#[model]
pub struct OrderAddition {
    #[key]
    pub sale_id: Uuid,
    pub shop_id: Uuid,
    pub order_id: Uuid,
    pub reason: Option<AdditionReason>,
}

impl OrderAddition {
    /// Those of `orders`.
    pub async fn of_orders(orders: impl IntoIterator<Item = Uuid>) -> laravel::Result<Vec<Self>> {
        let orders: HashSet<Uuid> = orders.into_iter().collect();
        Self::query()
            .filter(Self::order_id.is_in(orders))
            .get()
            .await
    }

    /// Those of `sales` that added to an order.
    pub async fn of_sales(sales: impl IntoIterator<Item = Uuid>) -> laravel::Result<Vec<Self>> {
        Self::query().filter(Self::sale_id.is_in(sales)).get().await
    }
}
