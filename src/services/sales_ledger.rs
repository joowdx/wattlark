//! Rows ⇄ audit entries for the POS tables (003 research R4a). Triggers stop edits through the
//! app; this catches an edit made by someone who dropped a trigger: every stored row must equal
//! the audit entry written with it, and every POS entry must still have its row.
//!
//! The `*_data` builders are the single source of an entry's `data`: actions write them, the check
//! compares them. An entry may carry extra keys (`previous_minor`, `pending`); only these count.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::models::{
    AuditEntry, ChainStatus, ItemPrice, Sale, SaleLine, Shift, VoidDecision, VoidRequest,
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
        "float_minor": shift.float_minor,
        "opened_phone_id": shift.opened_phone_id,
    })
}

pub fn shift_close_data(shift: &Shift) -> Value {
    json!({
        "closed_by": shift.closed_by,
        "closed_ms": shift.closed_ms,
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

fn sale_columns(sale: &Sale) -> Value {
    json!({
        "shift_id": sale.shift_id,
        "recorded_by": sale.recorded_by,
        "ts_ms": sale.ts_ms,
        "payment": sale.payment,
        "gcash_ref": sale.gcash_ref,
        "total_minor": sale.total_minor,
        "submit_key": sale.submit_key,
        "phone_id": sale.phone_id,
    })
}

fn line_data(line: &SaleLine) -> Value {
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

/// Which row an entry records, if it records a POS row.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Slot {
    Price(Uuid),
    ShiftOpen(Uuid),
    ShiftClose(Uuid),
    Sale(Uuid),
    VoidRequest(Uuid),
    VoidDecision(Uuid),
}

struct Entry {
    id: Uuid,
    shop: Option<Uuid>,
    data: Value,
}

fn slot(entry: &AuditEntry, data: &Value) -> Option<Slot> {
    let id = entry.entity_id;
    Some(match (entry.entity.as_str(), entry.action.as_str()) {
        ("item", "create" | "set_price") => Slot::Price(data["price_id"].as_str()?.parse().ok()?),
        ("shift", "open") => Slot::ShiftOpen(id),
        ("shift", "close") => Slot::ShiftClose(id),
        ("sale", "record") => Slot::Sale(id),
        ("void", "request") => Slot::VoidRequest(id),
        ("void", "approve" | "reject") => Slot::VoidDecision(id),
        _ => return None,
    })
}

/// The first mismatch between the POS rows and their entries, or None when they agree.
pub async fn check() -> laravel::Result<Option<ChainStatus>> {
    Ok(walk().await?.err())
}

/// Ends the walk with the first mismatch found.
macro_rules! found {
    ($e:expr) => {
        match $e {
            Ok(v) => v,
            Err(status) => return Ok(Err(status)),
        }
    };
}

async fn walk() -> laravel::Result<Result<(), ChainStatus>> {
    let mut ledger = Ledger::default();
    for entry in AuditEntry::query()
        .order_by(AuditEntry::ts_ms)
        .get()
        .await?
    {
        let data: Value = serde_json::from_str(&entry.data).unwrap_or(Value::Null);
        if let Some(slot) = slot(&entry, &data) {
            ledger.order.push(slot);
            let (id, shop) = (entry.id, entry.shop_id);
            ledger.entries.insert(slot, Entry { id, shop, data });
        }
    }

    for p in ItemPrice::query()
        .order_by(ItemPrice::from_ms)
        .get()
        .await?
    {
        found!(ledger.take(
            "item_prices",
            p.id,
            p.shop_id,
            Slot::Price(p.id),
            price_data(&p)
        ));
    }
    for shift in Shift::query().order_by(Shift::opened_ms).get().await? {
        let (id, shop) = (shift.id, shift.shop_id);
        found!(ledger.take(
            "shifts",
            id,
            shop,
            Slot::ShiftOpen(id),
            shift_open_data(&shift)
        ));
        if !shift.is_open() {
            let data = shift_close_data(&shift);
            found!(ledger.take("shifts", id, shop, Slot::ShiftClose(id), data));
        }
    }
    let mut lines: HashMap<Uuid, Vec<SaleLine>> = HashMap::new();
    for line in SaleLine::query().order_by(SaleLine::line_no).get().await? {
        lines.entry(line.sale_id).or_default().push(line);
    }
    for sale in Sale::query().order_by(Sale::ts_ms).get().await? {
        let slot = Slot::Sale(sale.id);
        let entry = found!(ledger.take("sales", sale.id, sale.shop_id, slot, sale_columns(&sale)));
        found!(same_lines(
            &entry,
            &lines.remove(&sale.id).unwrap_or_default()
        ));
    }
    if let Some(orphan) = lines.into_values().flatten().next() {
        return Ok(Err(unrecorded("sale_lines", orphan.id)));
    }
    for r in VoidRequest::query()
        .order_by(VoidRequest::ts_ms)
        .get()
        .await?
    {
        let data = void_request_data(&r);
        found!(ledger.take(
            "void_requests",
            r.id,
            r.shop_id,
            Slot::VoidRequest(r.id),
            data
        ));
    }
    for d in VoidDecision::query()
        .order_by(VoidDecision::ts_ms)
        .get()
        .await?
    {
        let data = void_decision_data(&d);
        found!(ledger.take(
            "void_decisions",
            d.id,
            d.shop_id,
            Slot::VoidDecision(d.id),
            data
        ));
    }

    // An entry still here lost its row.
    match ledger
        .order
        .iter()
        .find_map(|slot| ledger.entries.get(slot))
    {
        Some(entry) => Ok(Err(broken(entry.id))),
        None => Ok(Ok(())),
    }
}

#[derive(Default)]
struct Ledger {
    entries: HashMap<Slot, Entry>,
    order: Vec<Slot>,
}

impl Ledger {
    /// The row's entry, when it exists and records the row as stored.
    fn take(
        &mut self,
        table: &'static str,
        id: Uuid,
        shop: Uuid,
        slot: Slot,
        want: Value,
    ) -> Result<Entry, ChainStatus> {
        let entry = self.entries.remove(&slot).ok_or(unrecorded(table, id))?;
        let fields = want.as_object().into_iter().flatten();
        let same = entry.shop == Some(shop)
            && fields
                .into_iter()
                .all(|(k, v)| entry.data.get(k).unwrap_or(&Value::Null) == v);
        if same {
            Ok(entry)
        } else {
            Err(broken(entry.id))
        }
    }
}

/// A line the entry does not list is unrecorded; any other difference breaks the sale's entry.
fn same_lines(entry: &Entry, rows: &[SaleLine]) -> Result<(), ChainStatus> {
    let recorded = entry.data["lines"].as_array().cloned().unwrap_or_default();
    if let Some(row) = rows
        .iter()
        .find(|r| !recorded.iter().any(|l| l["line_no"] == r.line_no))
    {
        return Err(unrecorded("sale_lines", row.id));
    }
    let mut recorded = recorded;
    recorded.sort_by_key(|l| l["line_no"].as_i64());
    let stored: Vec<Value> = rows.iter().map(line_data).collect();
    if recorded == stored {
        Ok(())
    } else {
        Err(broken(entry.id))
    }
}

fn unrecorded(entity: &'static str, id: Uuid) -> ChainStatus {
    ChainStatus::Unrecorded { entity, id }
}

fn broken(first_bad_id: Uuid) -> ChainStatus {
    ChainStatus::Broken { first_bad_id }
}
