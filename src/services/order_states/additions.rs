//! What was added to an order after its first sale (024 research R6, R7).

use crate::models::{AdditionReason, Sale, SaleState, SoldItem};
use crate::services::order_replay::Addition;

/// A sale that added to an order.
pub struct AddedSale {
    pub sale: Sale,
    /// Why the owner should look at it.
    pub reason: Option<AdditionReason>,
    /// Something of it, or a single item it was taken with, is a tracked service.
    pub tracked: bool,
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

/// Those of `added` that the replay of the order counts.
pub(super) fn counted(voided_ms: Option<i64>, added: &[AddedSale]) -> Vec<Addition> {
    let added = added.iter().filter(|a| a.counts(voided_ms));
    let addition = |a: &AddedSale| Addition {
        ms: a.sale.ts_ms,
        tracked: a.tracked,
    };
    added.map(addition).collect()
}

/// Whether one of the add-ons `sold`, or the line of `bought` it was taken with, is tracked.
pub(super) fn any_tracked(sold: &[SoldItem], bought: &[SoldItem]) -> bool {
    let with = |add_on: &SoldItem| {
        let mut line = bought.iter().filter(|i| i.line_id == add_on.line_id);
        line.any(|i| i.taken_with.is_none() && i.tracked)
    };
    sold.iter().any(|add_on| add_on.tracked || with(add_on))
}
