//! What an item offers as add-ons (024 US1): the rules of a list, and a new set when it changes. A
//! set is never edited, so that a sale made offline is checked against what was offered then.

use std::collections::{HashMap, HashSet};

use laravel::model::create;
use laravel::str::Uuid;
use laravel::validation::InvalidInput;
use serde_json::{Value, json};

use crate::models::{
    AddOnSet, AddOnSetItem, AddOnSetNotFor, AddOns, AuditAction, AuditEntity, AuditEntry,
    CatalogueItem, ItemKind, ItemOptionValue, ItemWays, NewAuditEntry, NotFor, SoldAs, Way,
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
    save_not_for(actor, item, Some(add_ons), None, now_ms).await
}

/// As `save`, with the values of a variant that each is not for (025); `None` keeps what is stored.
pub(super) async fn save_not_for(
    actor: Uuid,
    item: &CatalogueItem,
    add_ons: Option<&[Uuid]>,
    not_for: Option<&NotFor>,
    now_ms: i64,
) -> laravel::Result<()> {
    if item.kind == ItemKind::Product {
        return if add_ons.unwrap_or_default().is_empty() {
            Ok(())
        } else {
            Err(refused("add_ons", "A product has no add-ons."))
        };
    }
    let before = AddOns::present([item.id]).await?.remove(&item.id);
    let stored: &[Uuid] = before.as_ref().map_or(&[], |set| &set.item_ids);
    let items = named(item.shop_id, [stored, add_ons.unwrap_or_default()].concat()).await?;

    // The form does not show a retired one, which is offered again when it is put back.
    let shown = |id: &&Uuid| items.get(id).is_some_and(|i| i.active);
    let same = add_ons.is_none_or(|sent| stored == sent || stored.iter().filter(shown).eq(sent));
    let add_ons = if same {
        stored
    } else {
        add_ons.unwrap_or_default()
    };
    let stored_not_for = before.as_ref().map(|set| set.not_for.clone());
    let stored_not_for = stored_not_for.unwrap_or_default();
    let mut not_for = not_for.unwrap_or(&stored_not_for).clone();
    not_for.retain(|id, values| add_ons.contains(id) && !values.is_empty());
    if same && not_for == stored_not_for {
        return Ok(());
    }
    if !same {
        check(item, add_ons, &items).await?;
    }
    // Two changes in one millisecond are two sets.
    let from_ms = before
        .as_ref()
        .map_or(now_ms, |add_ons| now_ms.max(add_ons.set.from_ms + 1));
    let next = add(actor, item, add_ons, not_for, from_ms).await?;
    tell(actor, item, &next, before.as_ref(), &items).await
}

/// Gives `item`, a new variant, what the variant `of` offers, also what is retired now.
pub(super) async fn copy(
    actor: Uuid,
    item: &CatalogueItem,
    of: Uuid,
    now_ms: i64,
) -> laravel::Result<()> {
    let offered = AddOns::present([of]).await?.remove(&of);
    let Some(offered) = offered.filter(|offered| !offered.item_ids.is_empty()) else {
        return Ok(());
    };
    let items = named(item.shop_id, offered.item_ids.clone()).await?;
    let next = add(actor, item, &offered.item_ids, offered.not_for, now_ms).await?;
    tell(actor, item, &next, None, &items).await
}

async fn named(shop: Uuid, ids: Vec<Uuid>) -> laravel::Result<HashMap<Uuid, CatalogueItem>> {
    let items = CatalogueItem::query()
        .filter(CatalogueItem::listed(shop))
        .filter(CatalogueItem::id.is_in(ids));
    Ok(items.get().await?.into_iter().map(|i| (i.id, i)).collect())
}

/// The change in the history: the new set, and the names of what is in it and was before.
async fn tell(
    actor: Uuid,
    item: &CatalogueItem,
    next: &AddOns,
    before: Option<&AddOns>,
    items: &HashMap<Uuid, CatalogueItem>,
) -> laravel::Result<()> {
    let sets = before.into_iter().chain([next]);
    let values = sets.flat_map(|set| set.not_for.values().flatten().copied());
    let values = ItemOptionValue::query().filter(ItemOptionValue::id.is_in(values));
    let values = values.order_by(ItemOptionValue::place).get().await?;
    let told = |set: Option<&AddOns>| -> Value {
        let one = |id: &Uuid| {
            let mut told = json!({ "id": id, "name": items.get(id).map(|i| &i.name) });
            if let Some(not_for) = set.and_then(|set| set.not_for.get(id)) {
                let of = values.iter().filter(|value| not_for.contains(&value.id));
                told["not_for"] = of.map(|value| value.name.as_str()).collect();
            }
            told
        };
        let ids = set.map_or(&[][..], |set| &set.item_ids);
        ids.iter().map(one).collect()
    };
    let mut data = sales_ledger::add_on_set_data(next);
    data["add_ons"] = json!({ "from": told(before), "to": told(Some(next)) });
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

/// Each one that cannot be an add-on of `item`, all at once.
async fn check(
    item: &CatalogueItem,
    add_ons: &[Uuid],
    items: &HashMap<Uuid, CatalogueItem>,
) -> laravel::Result<()> {
    let ways = ItemWays::of(add_ons.iter().copied()).await?;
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
            Some(other) if !ways.now(other).is_sold() => not_sold(other),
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
    not_for: NotFor,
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
    for (add_on, values) in &not_for {
        for value in values {
            create!(AddOnSetNotFor {
                set_id: set.id,
                add_on_id: *add_on,
                value_id: *value,
                shop_id: item.shop_id,
            })
            .await?;
        }
    }
    Ok(AddOns {
        set,
        item_ids: add_ons.to_vec(),
        not_for,
    })
}

/// Why `item` cannot be picked as something that is sold (027).
pub(super) fn not_sold(item: &CatalogueItem) -> String {
    format!(
        "{} is Not sold. Change that first, or pick another.",
        item.name
    )
}

pub(super) fn refused(field: &str, message: impl Into<String>) -> laravel::Error {
    let mut errors = InvalidInput::new();
    errors.add(field, message.into());
    errors.into()
}
