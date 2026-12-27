//! What an item offers as add-ons (024 US1): the rules of a list, and a new set when it changes. A
//! set is never edited, so that a sale made offline is checked against what was offered then.

use std::collections::{HashMap, HashSet};

use laravel::model::create;
use laravel::str::Uuid;
use laravel::validation::InvalidInput;
use serde_json::{Value, json};

use crate::models::{
    AddOnSet, AddOnSetItem, AddOns, AuditAction, AuditEntity, AuditEntry, CatalogueItem, ItemKind,
    ItemWays, NewAuditEntry, SoldAs, Way,
};
use crate::services::sales_ledger;

/// Stores `add_ons`, in the owner's order, as what `item` offers from now on, unless it offers them
/// already. Runs in the transaction that saves the item.
pub(super) async fn save(
    actor: Uuid,
    item: &CatalogueItem,
    add_ons: &[Uuid],
    now_ms: i64,
) -> laravel::Result<()> {
    if item.kind == ItemKind::Product {
        return if add_ons.is_empty() {
            Ok(())
        } else {
            Err(refused("add_ons", "A product has no add-ons."))
        };
    }
    let before = AddOns::present([item.id]).await?.remove(&item.id);
    let stored: &[Uuid] = before.as_ref().map_or(&[], |set| &set.item_ids);
    let items = CatalogueItem::query()
        .filter(CatalogueItem::shop_id.eq(item.shop_id))
        .filter(CatalogueItem::id.is_in(stored.iter().chain(add_ons).copied()));
    let items = items.get().await?.into_iter().map(|i| (i.id, i));
    let items: HashMap<Uuid, CatalogueItem> = items.collect();
    let ways = ItemWays::of(items.keys().copied()).await?;

    // The form does not show one that cannot be an add-on now, which is offered again when it can.
    let hidden = |id: &Uuid| {
        !items
            .get(id)
            .is_some_and(|i| i.active && ways.now(i).sold != SoldAs::Choice)
    };
    if stored == add_ons || stored.iter().filter(|id| !hidden(id)).eq(add_ons) {
        return Ok(());
    }
    check(item, add_ons, &items, &ways)?;
    let add_ons = &with_hidden(stored, add_ons, hidden);
    // Two changes in one millisecond are two sets.
    let from_ms = before
        .as_ref()
        .map_or(now_ms, |add_ons| now_ms.max(add_ons.set.from_ms + 1));
    let next = add(actor, item, add_ons, from_ms).await?;

    let told = |ids: &[Uuid]| -> Value {
        let one = |id: &Uuid| json!({ "id": id, "name": items.get(id).map(|i| &i.name) });
        ids.iter().map(one).collect()
    };
    let mut data = sales_ledger::add_on_set_data(&next);
    data["add_ons"] = json!({ "from": told(stored), "to": told(add_ons) });
    AuditEntry::append(NewAuditEntry {
        actor: Some(actor),
        shop: Some(item.shop_id),
        entity: AuditEntity::Item,
        entity_id: item.id,
        action: AuditAction::Update,
        data,
    })
    .await?;
    Ok(())
}

/// `add_ons` with those of `stored` that the form did not show, each after the one it was after.
fn with_hidden(stored: &[Uuid], add_ons: &[Uuid], hidden: impl Fn(&Uuid) -> bool) -> Vec<Uuid> {
    let mut all = add_ons.to_vec();
    for (i, id) in stored.iter().enumerate() {
        if hidden(id) && !all.contains(id) {
            let before = stored[..i].iter().rev();
            let after = before
                .filter_map(|b| all.iter().position(|a| a == b))
                .next();
            all.insert(after.map_or(0, |at| at + 1), *id);
        }
    }
    all
}

/// Each one that cannot be an add-on of `item`, all at once.
fn check(
    item: &CatalogueItem,
    add_ons: &[Uuid],
    items: &HashMap<Uuid, CatalogueItem>,
    ways: &ItemWays,
) -> laravel::Result<()> {
    let mut errors = InvalidInput::new();
    let mut seen = HashSet::new();
    for (i, id) in add_ons.iter().enumerate() {
        let message = match items.get(id) {
            None => "Pick an item from the price list.".to_owned(),
            Some(other) if other.id == item.id => "An item cannot be its own add-on.".to_owned(),
            Some(other) if !Way::settable(other.kind) => {
                format!(
                    "{} cannot be an add-on. Only products and services can.",
                    other.name
                )
            }
            Some(other) if !other.active => format!("{} is retired.", other.name),
            Some(other) if ways.now(other).sold == SoldAs::Choice => {
                format!(
                    "{} is Choice only. Change that first, or pick another.",
                    other.name
                )
            }
            Some(other) if !seen.insert(id) => format!("{} is already in the list.", other.name),
            Some(_) => continue,
        };
        errors.add(format!("add_ons.{i}"), message);
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.into())
    }
}

async fn add(
    actor: Uuid,
    item: &CatalogueItem,
    add_ons: &[Uuid],
    from_ms: i64,
) -> laravel::Result<AddOns> {
    let set = create!(AddOnSet {
        shop_id: item.shop_id,
        item_id: item.id,
        from_ms,
        set_by: actor,
    })
    .await?;
    for (place, id) in (1..).zip(add_ons) {
        create!(AddOnSetItem {
            set_id: set.id,
            shop_id: item.shop_id,
            place,
            add_on_id: *id,
        })
        .await?;
    }
    let item_ids = add_ons.to_vec();
    Ok(AddOns { set, item_ids })
}

pub(super) fn refused(field: &str, message: impl Into<String>) -> laravel::Error {
    let mut errors = InvalidInput::new();
    errors.add(field, message.into());
    errors.into()
}
