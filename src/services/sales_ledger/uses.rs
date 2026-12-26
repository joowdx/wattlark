//! What items use and what packages leave out of it (027), as their entries tell it.

use laravel::str::Uuid;
use serde_json::{Value, json};

use super::check::{Checked, Ledger, found};
use super::entries::Slot;
use crate::models::{LeftOut, Uses};

pub fn use_set_data(uses: &Uses) -> Value {
    let items = uses.items.iter().map(
        |used| json!({ "product_id": used.product, "amount": used.amount, "paused": used.paused }),
    );
    json!({
        "use_set": {
            "id": uses.set.id,
            "from_ms": uses.set.from_ms,
            "set_by": uses.set.set_by,
            "items": items.collect::<Vec<_>>(),
        },
    })
}

pub fn left_out_set_data(left_out: &LeftOut) -> Value {
    let items = left_out.items.iter();
    let items = items.map(|out| json!({ "part_id": out.part, "product_id": out.product }));
    json!({
        "left_out_set": {
            "id": left_out.set.id,
            "from_ms": left_out.set.from_ms,
            "set_by": left_out.set.set_by,
            "items": items.collect::<Vec<_>>(),
        },
    })
}

/// The row that an entry of an item records here, if it does.
pub(super) fn slot(item: Uuid, data: &Value) -> Option<Slot> {
    let id = |of: &str| data[of]["id"].as_str()?.parse().ok();
    let uses = id("use_set").map(|id| Slot::Uses(item, id));
    uses.or_else(|| id("left_out_set").map(|id| Slot::LeftOut(item, id)))
}

pub(super) async fn check(ledger: &mut Ledger) -> laravel::Result<Checked> {
    for uses in Uses::all().await?.into_values().flatten() {
        let set = &uses.set;
        let (slot, data) = (Slot::Uses(set.item_id, set.id), use_set_data(&uses));
        found!(ledger.take("use_sets", set.id, set.shop_id, slot, &data));
    }
    for left_out in LeftOut::all().await?.into_values().flatten() {
        let set = &left_out.set;
        let slot = Slot::LeftOut(set.package_id, set.id);
        let data = left_out_set_data(&left_out);
        found!(ledger.take("left_out_sets", set.id, set.shop_id, slot, &data));
    }
    Ok(Ok(()))
}
