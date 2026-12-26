//! An item with variants in the change history (data-model.md "In the change history"): how it was
//! and how it is, with ids, so that a rename is told from a removal.

use laravel::str::Uuid;
use serde_json::{Value, json};

use super::Stored;
use super::wanted::Wanted;
use crate::models::Family;

pub(super) fn stored(family: &Family) -> Value {
    let options = family.options.iter().map(|option| {
        let values = option.values.iter();
        let values = values.map(|value| json!({ "id": value.id, "name": value.name }));
        json!({
            "id": option.option.id,
            "name": option.option.name,
            "values": values.collect::<Vec<_>>(),
        })
    });
    json!({ "name": family.item.name, "options": options.collect::<Vec<_>>() })
}

/// `wanted` under the ids that it was stored with.
pub(super) fn saved(name: &str, wanted: &Wanted, ids: &Stored) -> Value {
    let one = |id: &Uuid, name: &str| json!({ "id": id, "name": name.trim() });
    let options = wanted
        .options
        .iter()
        .zip(ids)
        .map(|(option, (id, values))| {
            let values = option.values.iter().zip(values);
            let mut told = one(id, &option.name);
            told["values"] = values.map(|(value, id)| one(id, &value.name)).collect();
            told
        });
    json!({ "name": name, "options": options.collect::<Vec<_>>() })
}
