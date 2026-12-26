//! What a sale's lines cost: each at the price the seller saw (003 research R7). A wash or a dry is
//! sold only by a shop with an active machine for it, which is chosen later (014). A sale that waited on a tablet is priced as it was
//! paid: the item had that price before, and what was retired since still counts (013 research R4).

use laravel::validation::InvalidInput;

use super::sale_packages::{self, Misfit, PricedPart};
use super::sale_photos::Taken;
use super::sales::NewLine;
use super::{Made, Refusal, item_asks, item_ways};
use crate::models::{AskedFor, CatalogueItem, HeldReason, Machine, MachineKind, Shop, Way};
use crate::support::Money;

/// A line that passed every check, ready to store.
pub struct Priced {
    pub item: CatalogueItem,
    pub quantity: i64,
    pub unit: Money,
    pub total: Money,
    /// What is in one of it, when it is a package.
    pub parts: Vec<PricedPart>,
    /// What it asked for itself; a package leaves that to its parts.
    pub asked: AskedFor,
    pub taken: Taken,
}

/// Checks every line against the price list and the machines, collecting one error per line.
pub async fn price_lines(
    shop: &Shop,
    lines: &[NewLine],
    made: &Made,
) -> laravel::Result<Vec<Priced>> {
    let mut errors = InvalidInput::new();
    let mut price_changed = false;
    let mut priced = Vec::with_capacity(lines.len());
    for (i, line) in lines.iter().enumerate() {
        let item_field = format!("lines.{i}.item_id");
        let item = CatalogueItem::find(line.item_id)
            .await?
            .filter(|item| item.shop_id == shop.id);
        let Some(item) = item else {
            errors.add(item_field, "Pick an item from the price list.");
            continue;
        };
        if !item.active && !made.waited() {
            errors.add(item_field, format!("{} is no longer sold.", item.name));
            continue;
        }
        let asked = line.asked.unwrap_or_else(|| item.asked_for());
        if let Some((field, message)) = item_asks::misfit(asked, item.kind) {
            errors.add(format!("lines.{i}.{field}"), message);
            continue;
        }
        let taken = line.taken.for_asked(asked, line.quantity);
        if let Some((field, message)) = taken.misfit(asked, line.quantity, &item.name) {
            errors.add(format!("lines.{i}.{field}"), message);
            continue;
        }
        let unit = Money(line.shown_minor);
        let mut changed = Vec::new();
        if !item_ways::fits(&item, Way::sold_alone, made).await? {
            if made.waited() {
                return Err(never_alone(&item));
            }
            changed.push(format!("{} is not sold on its own any more.", item.name));
        }
        if made.waited() {
            if !made.accepted_despite(HeldReason::UnknownPrice)
                && !item.had_price(unit.0, made.ms).await?
            {
                return Err(unknown_price(shop, &item, unit));
            }
        } else {
            let Some(price) = item.current_price().await? else {
                errors.add(item_field.clone(), format!("{} has no price.", item.name));
                continue;
            };
            if price.price_minor != unit.0 {
                let shown = unit.format(&shop.currency);
                let now = Money(price.price_minor).format(&shop.currency);
                changed.push(format!("Price changed from {shown} to {now}."));
            }
        }
        let parts = match sale_packages::check(&item, line.quantity, &line.parts, made).await? {
            Ok(parts) => Some(parts),
            Err(Misfit::Unknown) => return Err(unknown_parts(&item)),
            Err(Misfit::Invalid(message)) => {
                errors.add(format!("lines.{i}.parts"), message);
                None
            }
            Err(Misfit::Changed) => {
                changed.push(format!(
                    "What is in {} changed. Check the sale again.",
                    item.name
                ));
                None
            }
        };
        // One message: a page shows only the first one of a field.
        if !changed.is_empty() {
            errors.add(item_field.clone(), changed.join(" "));
            price_changed = true;
        }
        let Some(parts) = parts else { continue };
        for kind in [MachineKind::Washer, MachineKind::Dryer] {
            let mut sold = parts.iter().map(|part| part.item.kind).chain([item.kind]);
            if sold.any(|sold| sold.machine() == Some(kind))
                && let Err(message) = check_machine(shop, kind, made).await?
            {
                errors.add(item_field.clone(), message);
            }
        }
        let Some(total) = unit.checked_mul(line.quantity) else {
            errors.add(format!("lines.{i}.quantity"), "This quantity is too large.");
            continue;
        };
        priced.push(Priced {
            quantity: line.quantity,
            unit,
            total,
            item,
            parts,
            asked,
            taken,
        });
    }
    if errors.is_empty() {
        return Ok(priced);
    }
    if price_changed {
        errors.add("_code", "price_changed");
    }
    Err(errors.into())
}

fn unknown_price(shop: &Shop, item: &CatalogueItem, price: Money) -> laravel::Error {
    let price = price.format(&shop.currency);
    Refusal::conflict(
        "unknown_price",
        "lines",
        format!(
            "{} never had the price {price} before this sale.",
            item.name
        ),
    )
}

fn never_alone(item: &CatalogueItem) -> laravel::Error {
    let message = format!("{} was never sold on its own before this sale.", item.name);
    Refusal::conflict("unknown_parts", "lines", message)
}

fn unknown_parts(package: &CatalogueItem) -> laravel::Error {
    let message = format!("{} never had these parts before this sale.", package.name);
    Refusal::conflict("unknown_parts", "lines", message)
}

/// `Err(message)` when the shop has no active machine of `kind`. One sold on a tablet had it
/// then, so it is not asked again.
async fn check_machine(
    shop: &Shop,
    kind: MachineKind,
    made: &Made,
) -> laravel::Result<Result<(), String>> {
    if made.waited() {
        return Ok(Ok(()));
    }
    let machines = Machine::query()
        .filter(Machine::shop_id.eq(shop.id))
        .filter(Machine::kind.eq(kind))
        .filter(Machine::active.eq(true));
    if machines.exists().await? {
        return Ok(Ok(()));
    }
    let name = match kind {
        MachineKind::Washer => "washer",
        MachineKind::Dryer => "dryer",
    };
    Ok(Err(format!("This shop has no active {name}.")))
}
