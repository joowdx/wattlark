//! The `data` of each POS entry.

use serde_json::{Value, json};

use crate::models::{
    ItemPrice, LaterPayment, PaymentCode, PaymentMethodVersion, PaymentUndoDecision,
    PaymentUndoRequest, Sale, SaleLine, Shift, ShiftMethodTotal, VoidDecision, VoidRequest,
};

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

pub fn shift_close_data(shift: &Shift, methods: &[ShiftMethodTotal]) -> Value {
    let mut data = shift_close_columns(shift);
    data["methods"] = methods.iter().map(method_total_data).collect();
    data
}

/// A version of a payment method, whole, with the code it shows.
pub fn method_data(version: &PaymentMethodVersion, code: Option<&PaymentCode>) -> Value {
    json!({
        "version_id": version.id,
        "method_id": version.method_id,
        "name": version.name,
        "active": version.active,
        "asks_reference": version.asks_reference,
        "code_id": version.code_id,
        "number": version.number,
        "full_name": version.full_name,
        "takes_amount": version.takes_amount,
        "from_ms": version.from_ms,
        "set_by": version.set_by,
        "code": code.map(code_data),
    })
}

/// The last version of a deleted method, whole, with its end.
pub fn method_end_data(version: &PaymentMethodVersion, code: Option<&PaymentCode>) -> Value {
    let mut data = method_data(version, code);
    data["superseded_ms"] = json!(version.superseded_ms);
    data
}

fn code_data(code: &PaymentCode) -> Value {
    json!({
        "id": code.id,
        "content": code.content,
        "kind": code.kind,
        "bank_id": code.bank_id,
        "account": code.account,
        "account_name": code.account_name,
        "added_by": code.added_by,
        "added_ms": code.added_ms,
    })
}

pub(super) fn method_total_data(total: &ShiftMethodTotal) -> Value {
    json!({
        "method_id": total.method_id,
        "name": total.name,
        "total_minor": total.total_minor,
    })
}

pub(super) fn shift_close_columns(shift: &Shift) -> Value {
    json!({
        "closed_by": shift.closed_by,
        "closed_ms": shift.closed_ms,
        "closed_arrived_ms": shift.closed_arrived_ms,
        "closed_certain": shift.closed_certain,
        "closed_key": shift.closed_key,
        "counted_minor": shift.counted_minor,
        "expected_minor": shift.expected_minor,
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

/// A payment for a sale to be paid later.
pub fn payment_data(payment: &LaterPayment) -> Value {
    json!({
        "sale_id": payment.sale_id,
        "shift_id": payment.shift_id,
        "payment": payment.payment,
        "payment_version_id": payment.payment_version_id,
        "payment_ref": payment.payment_ref,
        "ref_source": payment.ref_source,
        "ref_read": payment.ref_read,
        "photo_sha256": payment.photo_sha256,
        "amount_read_minor": payment.amount_read_minor,
        "amount_minor": payment.amount_minor,
        "user_id": payment.user_id,
        "ts_ms": payment.ts_ms,
        "arrived_ms": payment.arrived_ms,
        "time_certain": payment.time_certain,
        "phone_id": payment.phone_id,
        "submit_key": payment.submit_key,
    })
}

pub fn payment_undo_request_data(request: &PaymentUndoRequest) -> Value {
    json!({
        "payment_id": request.payment_id,
        "reason": request.reason,
        "requested_by": request.requested_by,
        "ts_ms": request.ts_ms,
        "arrived_ms": request.arrived_ms,
        "time_certain": request.time_certain,
        "submit_key": request.submit_key,
        "phone_id": request.phone_id,
    })
}

pub fn payment_undo_decision_data(decision: &PaymentUndoDecision) -> Value {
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
        "payment_version_id": sale.payment_version_id,
        "payment_ref": sale.payment_ref,
        "ref_source": sale.ref_source,
        "ref_read": sale.ref_read,
        "photo_sha256": sale.photo_sha256,
        "amount_read_minor": sale.amount_read_minor,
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
        "quantity": line.quantity,
        "unit_price_minor": line.unit_price_minor,
        "line_total_minor": line.line_total_minor,
    })
}
