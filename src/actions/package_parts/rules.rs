//! The rules of what a package has in it (018 US1, US3, 024 US4), checked before a new set of parts.

use std::collections::{HashMap, HashSet};

use laravel::str::Uuid;
use laravel::validation::InvalidInput;

use super::NewPart;
use crate::actions::add_on_sets::not_sold;
use crate::models::{CatalogueItem, ItemKind, ItemWays, SoldAs, Way};

/// The most and the fewest of one item in a package.
const QUANTITIES: std::ops::RangeInclusive<i64> = 1..=99;
const NAME_LENGTH: usize = 40;
/// As many as a line of a sale can have.
const MOST_PARTS: usize = 99;

/// Every rule of data-model.md "A package", all broken ones at once.
pub(super) async fn check(shop: Uuid, parts: &[NewPart]) -> laravel::Result<()> {
    let ids = parts.iter().flat_map(|p| p.items.iter().copied());
    let items = CatalogueItem::query()
        .filter(CatalogueItem::listed(shop))
        .filter(CatalogueItem::id.is_in(ids));
    let items = items.get().await?.into_iter().map(|i| (i.id, i));
    let items: HashMap<Uuid, CatalogueItem> = items.collect();
    let ways = ItemWays::of(items.keys().copied()).await?;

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
        if let Err(message) = check_items(part, &items, &ways) {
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
fn check_items(
    part: &NewPart,
    items: &HashMap<Uuid, CatalogueItem>,
    ways: &ItemWays,
) -> Result<(), String> {
    let mut own = Vec::with_capacity(part.items.len());
    for id in &part.items {
        let item = items.get(id).ok_or("Pick an item from the price list.")?;
        if !item.active {
            return Err(format!("{} is retired.", item.name));
        }
        if item.kind == ItemKind::Package {
            return Err("A package cannot be in another one.".to_owned());
        }
        if !ways.now(item).is_sold() {
            return Err(not_sold(item));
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
        return Err("A choice needs two different items or more.".to_owned());
    }
    if let Some(other) = own.iter().find(|item| !Way::settable(item.kind)) {
        return Err(format!(
            "{} cannot be chosen. Only products and services can.",
            other.name
        ));
    }
    if let Some(item) = own.iter().find(|item| add_on_only(item, ways)) {
        return Err(no_pick(item));
    }
    if !different.contains(&part.usual) {
        return Err("Say which one is the usual one.".to_owned());
    }
    Ok(())
}

pub(super) fn add_on_only(item: &CatalogueItem, ways: &ItemWays) -> bool {
    ways.now(item).sold == SoldAs::AddOn
}

pub(super) fn no_pick(item: &CatalogueItem) -> String {
    format!(
        "{} is Add-on only. Change that first, or pick another.",
        item.name
    )
}
