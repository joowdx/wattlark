//! The sales of an order in the attendant API, and when they added to it (024 research R6, R7).

use laravel::str::Uuid;
use serde::Serialize;

use crate::models::Sale;
use crate::services::order_replay::Addition;
use crate::services::order_states::OrderState;

/// One sale of an order: the one that made it, or one that added to it.
#[derive(Debug, Serialize)]
pub struct AppOrderSale {
    pub id: Uuid,
    /// The key of its record when this tablet made it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    pub total_minor: i64,
    pub paid: bool,
    pub voided: bool,
}

/// When something was added, for the replay.
#[derive(Debug, Serialize)]
pub struct AppAddition {
    pub ts_ms: i64,
    /// It gives the order's services more to do.
    pub tracked: bool,
}

impl AppOrderSale {
    /// Those of `state`, the first one first, as told to the tablet `phone`.
    pub(super) fn list(state: &OrderState, phone: Uuid) -> Vec<Self> {
        let told = |sale: &Sale, paid: bool, voided_ms: Option<i64>| Self {
            id: sale.id,
            key: (sale.phone_id == Some(phone)).then(|| sale.submit_key.clone()),
            total_minor: sale.total_minor,
            paid,
            voided: voided_ms.is_some(),
        };
        let added = state.added.iter();
        let added = added.map(|a| told(&a.sale, a.paid, a.voided_ms));
        let first = told(&state.sale, state.paid, state.voided_ms);
        std::iter::once(first).chain(added).collect()
    }
}

impl AppAddition {
    pub(super) fn list(state: &OrderState) -> Vec<Self> {
        let told = |added: Addition| Self {
            ts_ms: added.ms,
            tracked: added.tracked,
        };
        state.counted().into_iter().map(told).collect()
    }
}
