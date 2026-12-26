//! The walk over rows and entries.

use std::collections::HashMap;

use laravel::str::Uuid;

use super::data::{
    method_data, method_end_data, method_total_data, part_set_data, payment_data,
    payment_undo_decision_data, payment_undo_request_data, price_data, shift_close_columns,
    shift_open_data, void_decision_data, void_request_data,
};
use super::entries::{Slot, slot};
use super::offers;
use super::photo_changes::photo_change_data;
use super::receipts::Receipts;
use super::received;
use super::sales;
use super::uses;
use crate::models::{
    ChainStatus, ItemPrice, LaterPayment, PartSet, PaymentCode, PaymentMethodVersion,
    PaymentUndoDecision, PaymentUndoRequest, ServicePhoto, ServicePhotoChange, Shift,
    ShiftMethodTotal, VoidDecision, VoidRequest,
};
use crate::services::ledger::{self, broken, unrecorded};

pub(super) type Ledger = ledger::Ledger<Slot>;

/// The first mismatch between the POS rows and their entries, or None when they agree.
pub async fn check() -> laravel::Result<Option<ChainStatus>> {
    let mut ledger = Ledger::read(slot).await?;
    let mut found = prices(&mut ledger).await?;
    if found.is_ok() {
        found = packages(&mut ledger).await?;
    }
    if found.is_ok() {
        found = offers::check(&mut ledger).await?;
    }
    if found.is_ok() {
        found = uses::check(&mut ledger).await?;
    }
    if found.is_ok() {
        found = methods(&mut ledger).await?;
    }
    if found.is_ok() {
        found = shifts(&mut ledger).await?;
    }
    if found.is_ok() {
        found = sales::check(&mut ledger).await?;
    }
    if found.is_ok() {
        found = voids(&mut ledger).await?;
    }
    if found.is_ok() {
        found = payments(&mut ledger).await?;
    }
    if found.is_ok() {
        found = photo_changes(&mut ledger).await?;
    }
    if found.is_ok() {
        found = received::check(&mut ledger).await?;
    }
    Ok(match found {
        Err(status) => Some(status),
        Ok(()) => ledger.left().map(|entry| broken(entry.id)),
    })
}

/// The first mismatch of one kind of row, if any.
pub(super) type Checked = Result<(), ChainStatus>;

/// Ends the walk with the first mismatch found.
macro_rules! found {
    ($e:expr) => {
        match $e {
            Ok(v) => v,
            Err(status) => return Ok(Err(status)),
        }
    };
}
pub(super) use found;

async fn prices(ledger: &mut Ledger) -> laravel::Result<Checked> {
    let prices = ItemPrice::query().order_by(ItemPrice::from_ms);
    for p in prices.get().await? {
        let slot = Slot::Price(p.id);
        found!(ledger.take("item_prices", p.id, p.shop_id, slot, &price_data(&p)));
    }
    Ok(Ok(()))
}

async fn packages(ledger: &mut Ledger) -> laravel::Result<Checked> {
    for (package, sets) in PartSet::all().await? {
        for set in sets {
            let slot = Slot::Parts(package, set.from_ms());
            let data = part_set_data(&set);
            if let Some(first) = set.parts.first() {
                let part = &first.part;
                found!(ledger.take("package_parts", part.id, part.shop_id, slot, &data));
            }
        }
    }
    Ok(Ok(()))
}

/// Each version of each method, with the code it shows, and the end of a last one. A code no version
/// shows has no entry.
async fn methods(ledger: &mut Ledger) -> laravel::Result<Checked> {
    let codes = PaymentCode::query().order_by(PaymentCode::added_ms);
    let codes = codes.get().await?;
    let versions = PaymentMethodVersion::query().order_by(PaymentMethodVersion::from_ms);
    let versions = versions.get().await?;
    for (at, v) in versions.iter().enumerate() {
        let code = codes.iter().find(|c| Some(c.id) == v.code_id);
        let (table, data) = ("payment_method_versions", method_data(v, code));
        found!(ledger.take(table, v.id, v.shop_id, Slot::Method(v.id), &data));
        let replaced = versions[at + 1..]
            .iter()
            .any(|next| next.method_id == v.method_id);
        if v.superseded_ms.is_some() && !replaced {
            let data = method_end_data(v, code);
            found!(ledger.take(table, v.id, v.shop_id, Slot::MethodEnd(v.id), &data));
        }
    }
    let shown = |code: &&PaymentCode| versions.iter().any(|v| v.code_id == Some(code.id));
    let spare = codes.iter().find(|code| !shown(code));
    Ok(spare.map_or(Ok(()), |code| Err(unrecorded("payment_codes", code.id))))
}

async fn shifts(ledger: &mut Ledger) -> laravel::Result<Checked> {
    let mut totals: HashMap<Uuid, Vec<ShiftMethodTotal>> = HashMap::new();
    for total in ShiftMethodTotal::query().get().await? {
        totals.entry(total.shift_id).or_default().push(total);
    }
    for shift in Shift::query().order_by(Shift::opened_ms).get().await? {
        let (id, shop) = (shift.id, shift.shop_id);
        let opened = shift_open_data(&shift);
        found!(ledger.take("shifts", id, shop, Slot::ShiftOpen(id), &opened));
        if shift.is_open() {
            continue;
        }
        let closed = shift_close_columns(&shift);
        let entry = found!(ledger.take("shifts", id, shop, Slot::ShiftClose(id), &closed));
        let rows = totals.remove(&id).unwrap_or_default();
        let rows = rows.iter().map(|t| (t.id, method_total_data(t))).collect();
        found!(entry.lists("methods", "method_id", "shift_method_totals", rows));
    }
    let orphan = totals.into_values().flatten().next();
    Ok(orphan.map_or(Ok(()), |t| Err(unrecorded("shift_method_totals", t.id))))
}

async fn voids(ledger: &mut Ledger) -> laravel::Result<Checked> {
    let requests = VoidRequest::query().order_by(VoidRequest::ts_ms);
    for r in requests.get().await? {
        let (slot, data) = (Slot::VoidRequest(r.id), void_request_data(&r));
        found!(ledger.take("void_requests", r.id, r.shop_id, slot, &data));
    }
    let decisions = VoidDecision::query().order_by(VoidDecision::ts_ms);
    for d in decisions.get().await? {
        let (slot, data) = (Slot::VoidDecision(d.id), void_decision_data(&d));
        found!(ledger.take("void_decisions", d.id, d.shop_id, slot, &data));
    }
    Ok(Ok(()))
}

/// The payments for sales paid later, and what was asked and answered about taking them back.
async fn payments(ledger: &mut Ledger) -> laravel::Result<Checked> {
    let mut receipts = Receipts::of_later_payments().await?;
    let payments = LaterPayment::query().order_by(LaterPayment::ts_ms);
    for p in payments.get().await? {
        let (slot, data) = (Slot::Payment(p.id), payment_data(&p));
        let entry = found!(ledger.take("later_payments", p.id, p.shop_id, slot, &data));
        if entry.data["with"] != data["with"] {
            return Ok(Err(broken(entry.id)));
        }
        found!(receipts.take(p.sale_id, Some(p.id), &entry));
    }
    found!(receipts.left());
    let requests = PaymentUndoRequest::query().order_by(PaymentUndoRequest::ts_ms);
    for r in requests.get().await? {
        let (slot, data) = (
            Slot::PaymentUndoRequest(r.id),
            payment_undo_request_data(&r),
        );
        found!(ledger.take("payment_undo_requests", r.id, r.shop_id, slot, &data));
    }
    let decisions = PaymentUndoDecision::query().order_by(PaymentUndoDecision::ts_ms);
    for d in decisions.get().await? {
        let (slot, data) = (
            Slot::PaymentUndoDecision(d.id),
            payment_undo_decision_data(&d),
        );
        found!(ledger.take("payment_undo_decisions", d.id, d.shop_id, slot, &data));
    }
    Ok(Ok(()))
}

/// The photos changed after their sale: each change with the photo that went and the one that came.
async fn photo_changes(ledger: &mut Ledger) -> laravel::Result<Checked> {
    let changes = ServicePhotoChange::query().order_by(ServicePhotoChange::ts_ms);
    let changes = changes.get().await?;
    let sales: Vec<Uuid> = changes.iter().map(|change| change.sale_id).collect();
    let photos = ServicePhoto::of_sales(sales).await?;
    for c in changes {
        let removed = photos.iter().find(|p| Some(p.id) == c.removed_photo_id);
        let added = photos.iter().find(|p| p.change_id == Some(c.id));
        let (slot, data) = (
            Slot::PhotoChange(c.id),
            photo_change_data(&c, removed, added),
        );
        found!(ledger.take("service_photo_changes", c.id, c.shop_id, slot, &data));
    }
    Ok(Ok(()))
}
