//! What a product comes in (027 US6): its rules, and its place in the change history.

use serde_json::{Value, json};

use super::add_on_sets::refused;
use crate::models::{CatalogueItem, ItemKind, Pack};

const LONGEST_NAME: usize = 20;
const SIZES: std::ops::RangeInclusive<i64> = 2..=100_000;

/// As the owner filled it in; a size that cannot be read is out of range.
#[derive(Clone, Debug)]
pub struct WantedPack {
    pub name: String,
    pub units: Option<i64>,
}

impl From<Pack> for WantedPack {
    fn from(pack: Pack) -> Self {
        Self {
            name: pack.name,
            units: Some(pack.units),
        }
    }
}

/// What `sent` is stored as on an item of `kind`.
pub(super) fn checked(kind: ItemKind, sent: Option<&WantedPack>) -> laravel::Result<Option<Pack>> {
    let Some(sent) = sent else {
        return Ok(None);
    };
    if !kind.stocked() {
        return Err(refused("pack", "Only a product comes in something."));
    }
    let name = sent.name.trim();
    let named = (1..=LONGEST_NAME).contains(&name.chars().count());
    let units = sent.units.filter(|units| named && SIZES.contains(units));
    let units = units.ok_or_else(|| refused("pack", "Type a name and how many it holds."))?;
    Ok(Some(Pack {
        name: name.to_owned(),
        units,
    }))
}

/// The change to `next` for the history, with the unit that the words need; None when it stays.
pub(super) fn told(item: &CatalogueItem, next: Option<&Pack>, unit: Option<&str>) -> Option<Value> {
    let now = item.pack();
    let unit = unit.or(item.unit.as_deref());
    (now.as_ref() != next).then(|| json!({ "from": now, "to": next, "unit": unit }))
}
