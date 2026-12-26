//! Which money row an entry of the history records.

use laravel::str::Uuid;
use serde_json::Value;

use super::{offers, uses};
use crate::models::AuditEntry;

/// Which row an entry records, if it records a POS row.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Slot {
    Price(Uuid),
    /// What is in a package from a time on.
    Parts(Uuid, i64),
    /// How an item is sold from a time on, and what it offers.
    Way(Uuid, Uuid),
    AddOns(Uuid, Uuid),
    /// What an item uses from a time on, and what a package leaves out of it.
    Uses(Uuid, Uuid),
    LeftOut(Uuid, Uuid),
    /// A version of a payment method.
    Method(Uuid),
    /// The end of a method's last version, which deleted the method.
    MethodEnd(Uuid),
    ShiftOpen(Uuid),
    ShiftClose(Uuid),
    Sale(Uuid),
    VoidRequest(Uuid),
    VoidDecision(Uuid),
    /// Money taken for a sale paid later.
    Payment(Uuid),
    PaymentUndoRequest(Uuid),
    PaymentUndoDecision(Uuid),
    /// A photo changed after the sale, with the photo that came.
    PhotoChange(Uuid),
    /// The owner's tick of a payment, or its taking away.
    Received(Uuid),
}

pub(super) fn slot(entry: &AuditEntry, data: &Value) -> Option<Slot> {
    let id = entry.entity_id;
    let named = |field: &str| data[field].as_str()?.parse().ok();
    let parts = data["package_from_ms"].as_i64();
    let parts = parts.map(|from_ms| Slot::Parts(id, from_ms));
    Some(match (entry.entity.as_str(), entry.action.as_str()) {
        ("item", "set_parts") => parts?,
        ("item", "carry_over") if parts.is_some() => parts?,
        ("item", "update") => of_item(id, data)?,
        ("item", "carry_over") if data["price_id"].is_null() => of_item(id, data)?,
        ("item", "create" | "set_price" | "carry_over") => Slot::Price(named("price_id")?),
        ("payment_method", "create" | "update" | "carry_over") => {
            Slot::Method(named("version_id")?)
        }
        ("payment_method", "delete") => Slot::MethodEnd(named("version_id")?),
        ("shift", "open") => Slot::ShiftOpen(id),
        ("shift", "close") => Slot::ShiftClose(id),
        ("sale", "record") => Slot::Sale(id),
        ("void", "request") => Slot::VoidRequest(id),
        ("void", "approve" | "reject") => Slot::VoidDecision(id),
        ("payment", "record") => Slot::Payment(id),
        ("payment", "update") => Slot::Received(named("entry_id")?),
        ("payment_undo", "request") => Slot::PaymentUndoRequest(id),
        ("payment_undo", "approve" | "reject") => Slot::PaymentUndoDecision(id),
        ("service_photo", "record") => Slot::PhotoChange(id),
        _ => return None,
    })
}

fn of_item(item: Uuid, data: &Value) -> Option<Slot> {
    offers::slot(item, data).or_else(|| uses::slot(item, data))
}
