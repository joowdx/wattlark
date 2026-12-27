//! What is in a package (018 US1, US3): the rules of its parts, and a new set of them when they
//! change. A set is never edited, so that a sale made offline is checked against what the package
//! had then (research R3).

mod rules;

use std::collections::{HashMap, HashSet};

use laravel::model::create;
use laravel::str::Uuid;
use serde_json::json;

use super::Refusal;
use super::add_on_sets::refused;
use crate::models::package_part::listed;
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, CatalogueItem, ItemKind, ItemWays, NewAuditEntry,
    PackagePart, PackagePartItem, PartSet, SetPart,
};
use crate::services::sales_ledger;

/// One part as the owner filled it in. With a name it is a choice of `items`.
#[derive(Clone, Debug)]
pub struct NewPart {
    pub name: Option<String>,
    pub quantity: i64,
    pub items: Vec<Uuid>,
    pub usual: Uuid,
}

impl NewPart {
    fn is(&self, stored: &SetPart) -> bool {
        let items: HashSet<Uuid> = self.items.iter().copied().collect();
        let theirs: HashSet<Uuid> = stored.items.iter().map(|i| i.item_id).collect();
        self.name == stored.part.name
            && self.quantity == stored.part.quantity
            && Some(self.usual) == stored.usual()
            && items == theirs
    }
}

/// Stores `parts` as what `item` has in it from now on, unless it has them already. Runs in the
/// transaction that saves the item.
pub(super) async fn save(
    actor: Uuid,
    item: &CatalogueItem,
    parts: &[NewPart],
    now_ms: i64,
) -> laravel::Result<()> {
    if item.kind != ItemKind::Package {
        return Err(refused("parts", "Only a package has other items in it."));
    }
    let before = PartSet::present([item.id]).await?.remove(&item.id);
    if before.as_ref().is_some_and(|set| same(set, parts)) {
        return Ok(());
    }
    rules::check(item.shop_id, parts).await?;
    // Two changes in one millisecond are two sets.
    let from_ms = before
        .as_ref()
        .map_or(now_ms, |set| now_ms.max(set.from_ms() + 1));
    let set = add(actor, item, parts, from_ms).await?;

    let named = before.iter().chain([&set]).flat_map(PartSet::item_ids);
    let names = names(named).await?;
    let mut data = sales_ledger::part_set_data(&set);
    data["contents"] = json!({
        "from": before.map(|set| set.in_words(&names)),
        "to": set.in_words(&names),
    });
    AuditEntry::append(NewAuditEntry {
        actor: Some(actor),
        shop: Some(item.shop_id),
        entity: AuditEntity::Item,
        entity_id: item.id,
        action: AuditAction::SetParts,
        data,
    })
    .await?;
    Ok(())
}

/// Refuses to retire an item that a package on sale has in it, and to put back a package that has a
/// retired one (FR-007).
pub(super) async fn check_active(item: &CatalogueItem, active: bool) -> laravel::Result<()> {
    match (item.kind, active) {
        (ItemKind::Package, false) => Ok(()),
        (ItemKind::Package, true) => refuse_parts(item).await,
        (_, true) => Ok(()),
        (_, false) => {
            refuse_in_a_package("active", item.shop_id, &item.name, &[item.id], false).await
        }
    }
}

/// Refuses to delete an item whose rows are `items` while a package, on sale or retired, has it.
pub(super) async fn check_deleted(shop: Uuid, name: &str, items: &[Uuid]) -> laravel::Result<()> {
    refuse_in_a_package("item", shop, name, items, true).await
}

/// Refuses `items`, one item or all variants of it, that a package on sale has, or a retired one
/// too, under `field`.
async fn refuse_in_a_package(
    field: &'static str,
    shop: Uuid,
    name: &str,
    items: &[Uuid],
    retired_too: bool,
) -> laravel::Result<()> {
    let packages = CatalogueItem::query()
        .filter(CatalogueItem::listed(shop))
        .filter(CatalogueItem::kind.eq(ItemKind::Package))
        .order_by(CatalogueItem::name);
    let mut packages = packages.get().await?;
    packages.retain(|package| package.active || retired_too);
    let sets = PartSet::present(packages.iter().map(|p| p.id)).await?;
    let has = |p: &&CatalogueItem| {
        let set = sets.get(&p.id);
        set.is_some_and(|set| items.iter().any(|item| set.has(*item)))
    };
    let with: Vec<&str> = packages
        .iter()
        .filter(has)
        .map(|p| p.name.as_str())
        .collect();
    let those = match with.len() {
        0 => return Ok(()),
        1 => "that package",
        _ => "those packages",
    };
    Err(Refusal::conflict(
        "in_package",
        field,
        format!(
            "{name} is in {}. Change {those} first.",
            listed(&with, "and")
        ),
    ))
}

async fn refuse_parts(package: &CatalogueItem) -> laravel::Result<()> {
    let Some(set) = PartSet::present([package.id]).await?.remove(&package.id) else {
        return Ok(());
    };
    refuse_retired_parts(package, &set).await?;
    refuse_not_sold(&set).await?;
    refuse_picks(&set).await
}

/// Refuses parts and picks that became Not sold while the package was retired (027).
async fn refuse_not_sold(set: &PartSet) -> laravel::Result<()> {
    let items = CatalogueItem::query()
        .filter(CatalogueItem::id.is_in(set.item_ids()))
        .order_by(CatalogueItem::name);
    let items = items.get().await?;
    let ways = ItemWays::of(items.iter().map(|i| i.id)).await?;
    let not_sold = items.iter().filter(|item| !ways.now(item).is_sold());
    let names: Vec<&str> = not_sold.map(|item| item.name.as_str()).collect();
    if names.is_empty() {
        return Ok(());
    }
    let names = listed(&names, "and");
    Err(refused("active", format!("Take {names} out of it first.")))
}

/// Refuses at the first choice with a pick that became Add-on only while the package was retired.
async fn refuse_picks(set: &PartSet) -> laravel::Result<()> {
    let items = CatalogueItem::query().filter(CatalogueItem::id.is_in(set.item_ids()));
    let items = items.get().await?;
    let ways = ItemWays::of(items.iter().map(|i| i.id)).await?;
    for (i, part) in set.parts.iter().enumerate() {
        let mut picks = items.iter().filter(|item| part.has(item.id));
        if part.part.name.is_some()
            && let Some(item) = picks.find(|item| rules::add_on_only(item, &ways))
        {
            return Err(refused(&format!("parts.{i}"), rules::no_pick(item)));
        }
    }
    Ok(())
}

async fn refuse_retired_parts(package: &CatalogueItem, set: &PartSet) -> laravel::Result<()> {
    let items = CatalogueItem::query()
        .filter(CatalogueItem::id.is_in(set.item_ids()))
        .filter(CatalogueItem::active.eq(false))
        .order_by(CatalogueItem::name);
    let items = items.get().await?;
    let retired: Vec<&str> = items.iter().map(|i| i.name.as_str()).collect();
    let (are, them) = match retired.len() {
        0 => return Ok(()),
        1 => ("is", "it"),
        _ => ("are", "them"),
    };
    Err(Refusal::conflict(
        "parts_retired",
        "active",
        format!(
            "{} {are} retired. Put {them} back or change what is in {} first.",
            listed(&retired, "and"),
            package.name
        ),
    ))
}

fn same(set: &PartSet, parts: &[NewPart]) -> bool {
    set.parts.len() == parts.len() && parts.iter().zip(&set.parts).all(|(new, old)| new.is(old))
}

async fn add(
    actor: Uuid,
    item: &CatalogueItem,
    parts: &[NewPart],
    from_ms: i64,
) -> laravel::Result<PartSet> {
    let mut stored = Vec::with_capacity(parts.len());
    for (part_no, new) in (1..).zip(parts) {
        let part = create!(PackagePart {
            shop_id: item.shop_id,
            package_id: item.id,
            from_ms: from_ms,
            part_no: part_no,
            quantity: new.quantity,
            name: new.name.clone(),
            set_by: actor,
        })
        .await?;
        let mut items = Vec::with_capacity(new.items.len());
        for id in &new.items {
            let of_part = create!(PackagePartItem {
                shop_id: item.shop_id,
                part_id: part.id,
                item_id: *id,
                usual: *id == new.usual,
            });
            items.push(of_part.await?);
        }
        items.sort_by_key(|i| i.id);
        stored.push(SetPart { part, items });
    }
    Ok(PartSet { parts: stored })
}

async fn names(ids: impl IntoIterator<Item = Uuid>) -> laravel::Result<HashMap<Uuid, String>> {
    let items = CatalogueItem::query().filter(CatalogueItem::id.is_in(ids));
    let items = items.get().await?;
    Ok(items.into_iter().map(|i| (i.id, i.name)).collect())
}
