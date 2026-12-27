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
    let ways = ItemWays::of(items.keys().copied()).await?;

    // The form does not show one that cannot be an add-on now, which is offered again when it can.
    let hidden = |id: &Uuid| {
        !items
            .get(id)
            .is_some_and(|i| i.active && ways.now(i).can_be_add_on())
    };
    let shown = || stored.iter().filter(|id| !hidden(id));
    let changed = add_ons.filter(|sent| stored != *sent && !shown().eq(*sent));
    let add_ons = &match changed {
        Some(sent) => {
            check(item, sent, &items, &ways)?;
            with_hidden(stored, sent, hidden)
        }
        None => stored.to_vec(),
    };
    let stored_not_for = before.as_ref().map(|set| set.not_for.clone());
    let stored_not_for = stored_not_for.unwrap_or_default();
    let mut not_for = not_for.map_or_else(
        || stored_not_for.clone(),
        |sent| {
            let kept = stored_not_for.iter().filter(|(id, _)| hidden(id));
            let kept = kept.map(|(id, values)| (*id, values.clone()));
            sent.clone().into_iter().chain(kept).collect()
        },
    );
    not_for.retain(|id, values| add_ons.contains(id) && !values.is_empty());
    // An item whose variants were turned off has no values to leave out.
    if !not_for.is_empty() && !has_values(item.id).await? {
        not_for.clear();
    }
    if changed.is_none() && not_for == stored_not_for {
        return Ok(());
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

/// Takes `gone` off what every item offers.
pub(super) async fn remove(
    actor: Uuid,
    shop: Uuid,
    gone: &[Uuid],
    now_ms: i64,
) -> laravel::Result<()> {
    let items = CatalogueItem::query()
        .filter(CatalogueItem::listed(shop))
        .order_by(CatalogueItem::name);
    let items = items.get().await?;
    let mut offers = AddOns::present(items.iter().map(|item| item.id)).await?;
    offers.retain(|_, set| set.item_ids.iter().any(|id| gone.contains(id)));
    for item in items.iter().filter(|item| !gone.contains(&item.id)) {
        let Some(before) = offers.get(&item.id) else {
            continue;
        };
        let stays = |id: &Uuid| !gone.contains(id);
        let kept: Vec<Uuid> = before.item_ids.iter().copied().filter(stays).collect();
        let mut not_for = before.not_for.clone();
        not_for.retain(|id, _| stays(id));
        let from_ms = now_ms.max(before.set.from_ms + 1);
        let next = add(actor, item, &kept, not_for, from_ms).await?;
        let names = named(shop, before.item_ids.clone()).await?;
        tell(actor, item, &next, Some(before), &names).await?;
    }
    Ok(())
}

async fn has_values(item: Uuid) -> laravel::Result<bool> {
    let now = CatalogueItem::find(item).await?;
    Ok(now.is_some_and(|now| now.family_id.is_some()))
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
