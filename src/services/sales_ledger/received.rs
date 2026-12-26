//! The entry data and the check of the owner's ticks (026 US3).

use serde_json::{Value, json};

use super::entries::Slot;
use crate::models::{ChainStatus, ReceivedEntry};
use crate::services::ledger::Ledger;

pub fn received_data(entry: &ReceivedEntry) -> Value {
    json!({
        "entry_id": entry.id,
        "sale_id": entry.sale_id,
        "payment_id": entry.payment_id,
        "received": entry.received,
        "user_id": entry.user_id,
        "ts_ms": entry.ts_ms,
    })
}

pub(super) async fn check(ledger: &mut Ledger<Slot>) -> laravel::Result<Result<(), ChainStatus>> {
    let entries = ReceivedEntry::query().order_by(ReceivedEntry::ts_ms);
    for e in entries.get().await? {
        let (slot, data) = (Slot::Received(e.id), received_data(&e));
        if let Err(status) = ledger.take("received_entries", e.id, e.shop_id, slot, &data) {
            return Ok(Err(status));
        }
    }
    Ok(Ok(()))
}
