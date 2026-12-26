//! How items are sold and what they offer (024), as their entries tell it.

use laravel::str::Uuid;
use serde_json::{Value, json};

use super::check::{Checked, Ledger};
use super::entries::Slot;
use crate::models::{AddOns, ItemWay};

pub fn way_data(way: &ItemWay) -> Value {
    json!({
        "way": {
            "id": way.id,
            "from_ms": way.from_ms,
            "sold": way.sold,
            "one_only": way.one_only,
            "set_by": way.set_by,
        },
    })
}

/// `not_for` only when there is one, so that the entries of 024 stay as they are.
pub fn add_on_set_data(add_ons: &AddOns) -> Value {
    let mut data = json!({
        "add_on_set": {
            "id": add_ons.set.id,
            "from_ms": add_ons.set.from_ms,
            "set_by": add_ons.set.set_by,
            "item_ids": add_ons.item_ids,
        },
    });
    if !add_ons.not_for.is_empty() {
        data["add_on_set"]["not_for"] = json!(add_ons.not_for);
    }
    data
}

/// The row that an entry of an item records here, if it does.
pub(super) fn slot(item: Uuid, data: &Value) -> Option<Slot> {
    let id = |of: &str| data[of]["id"].as_str()?.parse().ok();
    let way = id("way").map(|id| Slot::Way(item, id));
    way.or_else(|| id("add_on_set").map(|id| Slot::AddOns(item, id)))
}

pub(super) async fn check(ledger: &mut Ledger) -> laravel::Result<Checked> {
    for way in ItemWay::query().order_by(ItemWay::from_ms).get().await? {
        let slot = Slot::Way(way.item_id, way.id);
        let taken = ledger.take("item_ways", way.id, way.shop_id, slot, &way_data(&way));
        if let Err(status) = taken {
            return Ok(Err(status));
        }
    }
    for add_ons in AddOns::all().await?.into_values().flatten() {
        let set = &add_ons.set;
        let (slot, data) = (Slot::AddOns(set.item_id, set.id), add_on_set_data(&add_ons));
        if let Err(status) = ledger.take("add_on_sets", set.id, set.shop_id, slot, &data) {
            return Ok(Err(status));
        }
    }
    Ok(Ok(()))
}
