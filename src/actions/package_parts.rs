//! What is in a package (018 US1, US3): the rules of its parts, and a new set of them when they
//! change. A set is never edited, so that a sale made offline is checked against what the package
//! had then (research R3).

use std::collections::{HashMap, HashSet};

use laravel::model::create;
use laravel::str::Uuid;
use laravel::validation::InvalidInput;
use serde_json::json;

use super::Refusal;
use crate::models::package_part::listed;
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, CatalogueItem, ItemKind, NewAuditEntry, PackagePart,
    PackagePartItem, PartSet, SetPart,
};
use crate::services::sales_ledger;

/// The most and the fewest of one item in a package.
const QUANTITIES: std::ops::RangeInclusive<i64> = 1..=99;
const NAME_LENGTH: usize = 40;
/// As many as a line of a sale can have.
const MOST_PARTS: usize = 99;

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
    check(item.shop_id, parts).await?;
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
        (ItemKind::Package, true) => refuse_retired_parts(item).await,
        (_, true) => Ok(()),
        (_, false) => refuse_in_a_package(item).await,
    }
}

async fn refuse_in_a_package(item: &CatalogueItem) -> laravel::Result<()> {
    let packages = CatalogueItem::query()
        .filter(CatalogueItem::shop_id.eq(item.shop_id))
        .filter(CatalogueItem::kind.eq(ItemKind::Package))
        .filter(CatalogueItem::active.eq(true))
        .order_by(CatalogueItem::name);
    let packages = packages.get().await?;
    let sets = PartSet::present(packages.iter().map(|p| p.id)).await?;
    let has = |p: &&CatalogueItem| sets.get(&p.id).is_some_and(|set| set.has(item.id));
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
        "active",
        format!(
            "{} is in {}. Change {those} first.",
            item.name,
            listed(&with, "and")
        ),
    ))
}

async fn refuse_retired_parts(package: &CatalogueItem) -> laravel::Result<()> {
    let set = PartSet::present([package.id]).await?.remove(&package.id);
    let items = CatalogueItem::query()
        .filter(CatalogueItem::id.is_in(set.iter().flat_map(PartSet::item_ids)))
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

fn refused(field: &str, message: &str) -> laravel::Error {
    let mut errors = InvalidInput::new();
    errors.add(field, message);
    errors.into()
}

/// Every rule of data-model.md "A package", all broken ones at once.
async fn check(shop: Uuid, parts: &[NewPart]) -> laravel::Result<()> {
    let ids = parts.iter().flat_map(|p| p.items.iter().copied());
    let items = CatalogueItem::query()
        .filter(CatalogueItem::shop_id.eq(shop))
        .filter(CatalogueItem::id.is_in(ids));
    let items = items.get().await?.into_iter().map(|i| (i.id, i));
    let items: HashMap<Uuid, CatalogueItem> = items.collect();

    let mut errors = InvalidInput::new();
    let units = parts.iter().map(|p| p.quantity.max(0));
    if units.fold(0_i64, i64::saturating_add) < 2 {
        errors.add("parts", "A package needs at least two things in it.");
    }
    if parts.len() > MOST_PARTS {
        errors.add("parts", "A package can have at most 99 lines in it.");
    }
    let mut fixed = HashSet::new();
    for (i, part) in parts.iter().enumerate() {
        let at = format!("parts.{i}");
        if !QUANTITIES.contains(&part.quantity) {
            errors.add(format!("{at}.quantity"), "Use a number from 1 to 99.");
        }
        if let Err(message) = check_items(part, &items) {
            errors.add(at.clone(), message);
            continue;
        }
        match &part.name {
            Some(name) if name.is_empty() || name.chars().count() > NAME_LENGTH => {
                errors.add(format!("{at}.name"), "Use 1 to 40 characters.");
            }
            None if !fixed.insert(part.usual) => {
                let name = &items[&part.usual].name;
                let message = format!("{name} is already in it. Change how many instead.");
                errors.add(at, message);
            }
            _ => {}
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.into())
    }
}

/// The items of one part: on sale, no package, and as many as its kind of part takes.
fn check_items(part: &NewPart, items: &HashMap<Uuid, CatalogueItem>) -> Result<(), String> {
    let mut own = Vec::with_capacity(part.items.len());
    for id in &part.items {
        let item = items.get(id).ok_or("Pick an item from the price list.")?;
        if !item.active {
            return Err(format!("{} is retired.", item.name));
        }
        if item.kind == ItemKind::Package {
            return Err("A package cannot be in another one.".to_owned());
        }
        own.push(item);
    }
    let different: HashSet<&Uuid> = part.items.iter().collect();
    if part.name.is_none() {
        return if own.len() == 1 && part.items.contains(&part.usual) {
            Ok(())
        } else {
            Err("Pick one item, or name the choice.".to_owned())
        };
    }
    if different.len() < 2 || different.len() < own.len() {
        return Err("A choice needs two different products or more.".to_owned());
    }
    if let Some(other) = own.iter().find(|item| item.kind != ItemKind::Product) {
        return Err(format!(
            "{} is no product. Only products can be chosen.",
            other.name
        ));
    }
    if !different.contains(&part.usual) {
        return Err("Say which one is the usual one.".to_owned());
    }
    Ok(())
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
