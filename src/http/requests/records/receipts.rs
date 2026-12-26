//! What was read from the photo of a receipt (026 contracts/attendant-api.md).

use serde_json::Value;

use super::part;
use crate::actions::receipt_details::NewReceipt;

/// Read field by field, so that one of a wrong type is only missing.
pub(super) fn receipt(raw: &Value) -> NewReceipt {
    NewReceipt {
        reference: part(raw, "reference"),
        instapay: part(raw, "instapay"),
        day: part(raw, "day"),
        time: part(raw, "time"),
        account: part(raw, "account"),
        account_name: part(raw, "account_name"),
        fee_minor: part(raw, "fee_minor"),
        state: part(raw, "state"),
    }
}
