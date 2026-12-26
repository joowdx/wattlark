//! The `data` of each POS entry.

use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::models::{
    ItemKind, ItemPrice, LaterPayment, PartSet, PaymentCode, PaymentMethodVersion,
    PaymentUndoDecision, PaymentUndoRequest, Sale, SaleLine, SaleLinePart, ServicePhoto, Shift,
    ShiftMethodTotal, VoidDecision, VoidRequest,
};

pub fn sale_data(
    sale: &Sale,
    lines: &[SaleLine],
    parts: &[SaleLinePart],
    photos: &[ServicePhoto],
) -> Value {
    let mut parts = SaleLinePart::by_line(parts.to_vec());
    let mut of_line = |line: &SaleLine| parts.remove(&line.id).unwrap_or_default();
    let mut data = sale_columns(sale);
    data["lines"] = lines
        .iter()
        .map(|l| line_data(l, &of_line(l), photos))
        .collect();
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

/// What is in a package from a time on, as stored.
pub fn part_set_data(set: &PartSet) -> Value {
    let parts = set.parts.iter().map(|p| {
        let items = p
            .items
            .iter()
            .map(|i| json!({ "part_item_id": i.id, "item_id": i.item_id, "usual": i.usual }));
        json!({
            "part_id": p.part.id,
            "part_no": p.part.part_no,
            "quantity": p.part.quantity,
            "name": p.part.name,
            "items": items.collect::<Vec<_>>(),
        })
    });
    json!({
        "package_from_ms": set.from_ms(),
        "set_by": set.parts.first().map(|p| p.part.set_by),
        "parts": parts.collect::<Vec<_>>(),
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

/// The line of a package also has its parts. `photos` may have those of other lines too.
pub(super) fn line_data(line: &SaleLine, parts: &[SaleLinePart], photos: &[ServicePhoto]) -> Value {
    let mut data = json!({
        "line_no": line.line_no,
        "item_id": line.item_id,
        "item_name": line.item_name,
        "item_kind": line.item_kind,
        "quantity": line.quantity,
        "unit_price_minor": line.unit_price_minor,
        "line_total_minor": line.line_total_minor,
        "tracked": line.tracked,
        "asks_photo": line.asks_photo,
        "no_photo": line.no_photo,
        "photos": photo_data(photos, line.id, None),
    });
    if line.item_kind == ItemKind::Package {
        data["parts"] = parts.iter().map(|p| part_data(p, photos)).collect();
    }
    data
}

fn part_data(part: &SaleLinePart, photos: &[ServicePhoto]) -> Value {
    json!({
        "part_no": part.part_no,
        "item_id": part.item_id,
        "item_name": part.item_name,
        "item_kind": part.item_kind,
        "quantity": part.quantity,
        "unit_price_minor": part.unit_price_minor,
        "choice_name": part.choice_name,
        "tracked": part.tracked,
        "asks_photo": part.asks_photo,
        "no_photo": part.no_photo,
        "photos": photo_data(photos, part.sale_line_id, Some(part.id)),
    })
}

/// The photos of a line, or of a part of it: which pictures, not the pictures.
fn photo_data(photos: &[ServicePhoto], line: Uuid, part: Option<Uuid>) -> Value {
    let of_it = |p: &&ServicePhoto| p.sale_line_id == line && p.sale_part_id == part;
    let row = |p: &ServicePhoto| {
        json!({
            "piece": p.piece,
            "position": p.position,
            "sha256": p.sha256,
            "taken_ms": p.taken_ms,
        })
    };
    photos.iter().filter(of_it).map(row).collect()
}
