//! What an item asks for when it is sold, and whether it is followed in the queue (021 FR-001 to
//! FR-006): which kinds have a say in it, and its place in the change history.

use serde_json::{Map, Value, json};

use super::Refusal;
use crate::models::{AskedFor, Asks, CatalogueItem, ItemKind};

/// What the owner sent; `None` starts as the kind does, or keeps the stored value.
#[derive(Clone, Copy, Debug, Default)]
pub struct AskedChanges {
    pub photo: Option<Asks>,
    pub name: Option<Asks>,
    pub tracked: Option<bool>,
}

impl AskedChanges {
    /// `now` with what was sent, refused where an item of `kind` cannot have it.
    pub fn on(self, now: AskedFor, kind: ItemKind) -> laravel::Result<AskedFor> {
        if let Some((field, message)) = self.refused(kind) {
            return Err(Refusal::invalid(field, message));
        }
        Ok(AskedFor {
            photo: self.photo.unwrap_or(now.photo),
            name: self.name.unwrap_or(now.name),
            tracked: self.tracked.unwrap_or(now.tracked),
        })
    }

    fn refused(self, kind: ItemKind) -> Option<(&'static str, &'static str)> {
        let tracked = self.tracked.map(|_| "tracked");
        let photo = self.photo.map(|_| "asks_photo");
        let sent = photo.or(self.name.map(|_| "asks_name")).or(tracked);
        match kind {
            ItemKind::Service => None,
            ItemKind::Washer | ItemKind::Dryer => {
                tracked.zip(Some("A wash or a dry is always in the Queue."))
            }
            ItemKind::Product => sent.zip(Some("Nothing is asked for a product.")),
            ItemKind::Package => sent.zip(Some("A package asks for what its items ask for.")),
        }
    }
}

/// The field and the message when an item of `kind` cannot have asked for this at its sale.
pub(super) fn misfit(asked: AskedFor, kind: ItemKind) -> Option<(&'static str, &'static str)> {
    let sent = |asks: Asks| (asks != Asks::No).then_some(asks);
    let sent = AskedChanges {
        photo: sent(asked.photo),
        name: sent(asked.name),
        tracked: asked.tracked.then_some(true),
    };
    sent.refused(kind)
}

/// Puts the settings of `item` in the entry that adds it.
pub fn tell(item: &CatalogueItem, entry: &mut Value) {
    entry["asks_photo"] = json!(item.asks_photo);
    entry["asks_name"] = json!(item.asks_name);
    entry["tracked"] = json!(item.tracked);
}

/// Puts what `next` changes on `item` in the entry of the change.
pub fn tell_changes(item: &CatalogueItem, next: AskedFor, entry: &mut Map<String, Value>) {
    let now = item.asked_for();
    if next.photo != now.photo {
        let change = json!({ "from": now.photo, "to": next.photo });
        entry.insert("asks_photo".into(), change);
    }
    if next.name != now.name {
        let change = json!({ "from": now.name, "to": next.name });
        entry.insert("asks_name".into(), change);
    }
    if next.tracked != now.tracked {
        let change = json!({ "from": now.tracked, "to": next.tracked });
        entry.insert("tracked".into(), change);
    }
}
