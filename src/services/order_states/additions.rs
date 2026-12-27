//! What was added to an order after its first sale (024 research R6, R7).

use crate::models::{AdditionReason, Sale, SaleState};

/// A sale that added to an order.
pub struct AddedSale {
    pub sale: Sale,
    /// Why the owner should look at it.
    pub reason: Option<AdditionReason>,
    pub void: SaleState,
    pub voided_ms: Option<i64>,
    /// It needs no more money.
    pub paid: bool,
}

impl AddedSale {
    pub fn owed_minor(&self) -> Option<i64> {
        (!self.paid && self.voided_ms.is_none()).then_some(self.sale.total_minor)
    }

    /// Whether the order still has what it added. An order voided at `voided_ms` keeps what it had
    /// then, although that is voided too.
    pub(super) fn counts(&self, voided_ms: Option<i64>) -> bool {
        match (self.voided_ms, voided_ms) {
            (None, _) => true,
            (Some(own), Some(order)) => own >= order,
            (Some(_), None) => false,
        }
    }
}
