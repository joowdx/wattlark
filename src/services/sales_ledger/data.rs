//! The `data` of each POS entry.

use serde_json::{Value, json};

use crate::models::{ItemPrice, Sale, SaleLine, Shift, VoidDecision, VoidRequest};

pub fn sale_data(sale: &Sale, lines: &[SaleLine]) -> Value {
    let mut data = sale_columns(sale);
    data["lines"] = lines.iter().map(line_data).collect();
    data
}

pub fn shift_open_data(shift: &Shift) -> Value {
    json!({
        "opened_by": shift.opened_by,
        "opened_ms": shift.opened_ms,
        "opened_arrived_ms": shift.opened_arrived_ms,
        "opened_certain": shift.opened_certain,
        "opened_key": shift.opened_key,
        "overlaps_id": shift.overlaps_id,
        "float_minor": shift.float_minor,
        "opened_phone_id": shift.opened_phone_id,
    })
}

pub fn shift_close_data(shift: &Shift) -> Value {
    json!({
        "closed_by": shift.closed_by,
        "closed_ms": shift.closed_ms,
        "closed_arrived_ms": shift.closed_arrived_ms,
        "closed_certain": shift.closed_certain,
        "closed_key": shift.closed_key,
        "counted_minor": shift.counted_minor,
        "expected_minor": shift.expected_minor,
        "gcash_minor": shift.gcash_minor,
        "closed_phone_id": shift.closed_phone_id,
    })
}

pub fn price_data(price: &ItemPrice) -> Value {
    json!({
        "price_id": price.id,
        "price_minor": price.price_minor,
        "from_ms": price.from_ms,
        "set_by": price.set_by,
    })
}

pub fn void_request_data(request: &VoidRequest) -> Value {
    json!({
        "sale_id": request.sale_id,
        "reason": request.reason,
        "requested_by": request.requested_by,
        "ts_ms": request.ts_ms,
        "arrived_ms": request.arrived_ms,
        "time_certain": request.time_certain,
        "submit_key": request.submit_key,
        "phone_id": request.phone_id,
    })
}

pub fn void_decision_data(decision: &VoidDecision) -> Value {
    json!({
        "request_id": decision.request_id,
        "outcome": decision.outcome,
        "note": decision.note,
        "decided_by": decision.decided_by,
        "ts_ms": decision.ts_ms,
    })
}

pub(super) fn sale_columns(sale: &Sale) -> Value {
    json!({
        "shift_id": sale.shift_id,
        "recorded_by": sale.recorded_by,
        "ts_ms": sale.ts_ms,
        "arrived_ms": sale.arrived_ms,
        "time_certain": sale.time_certain,
        "payment": sale.payment,
        "gcash_ref": sale.gcash_ref,
        "total_minor": sale.total_minor,
        "submit_key": sale.submit_key,
        "phone_id": sale.phone_id,
    })
}

pub(super) fn line_data(line: &SaleLine) -> Value {
    json!({
        "line_no": line.line_no,
        "item_id": line.item_id,
        "item_name": line.item_name,
        "item_kind": line.item_kind,
        "machine_id": line.machine_id,
        "quantity": line.quantity,
        "unit_price_minor": line.unit_price_minor,
        "line_total_minor": line.line_total_minor,
    })
}
