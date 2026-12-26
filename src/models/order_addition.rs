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
