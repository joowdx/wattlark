//! What a sale's lines cost: each at the price the seller saw (003 research R7). A wash or a dry is
//! sold only by a shop with an active machine for it, which is chosen later (014). A sale that waited on a tablet is priced as it was
//! paid: the item had that price before, and what was retired since still counts (013 research R4), but
//! not what now comes in variants, as nobody knows which one it was (025 research R6).

use laravel::validation::InvalidInput;

use super::sale_add_ons::{self, PricedAddOn, With};
use super::sale_packages::{self, Misfit, PricedPart};
use super::sale_photos::Taken;
use super::sales::NewLine;
use super::single_items::SingleItems;
use super::{Made, Refusal, item_asks, item_ways};
use crate::models::{
    AskedFor, CatalogueItem, Families, HeldReason, Machine, MachineKind, Shop, SoldVariant, Way,
};
use crate::support::Money;

/// A line that passed every check, ready to store.
pub struct Priced {
    pub item: CatalogueItem,
    /// Its names, when it is a variant (025).
    pub variant: Option<SoldVariant>,
    pub quantity: i64,
    pub unit: Money,
    pub total: Money,
    /// What is in one of it, when it is a package.
    pub parts: Vec<PricedPart>,
    /// What it asked for itself; a package leaves that to its parts.
    pub asked: AskedFor,
    pub taken: Taken,
    /// What was taken with each single item, on top of `total`.
    pub add_ons: Vec<PricedAddOn>,
}

impl Priced {
    /// What it asked for, with each of its parts and add-ons.
    pub(super) fn all_asked(&self) -> impl Iterator<Item = AskedFor> {
        let parts = self.parts.iter().map(|part| part.asked);
        let add_ons = self.add_ons.iter().map(|add_on| add_on.asked);
        parts.chain(add_ons).chain([self.asked])
    }

    /// What the line itself asks for, with its add-ons.
    pub(super) fn single_items(&self) -> SingleItems {
        SingleItems {
            asked: self.asked,
            pieces: self.quantity,
            add_ons: self.add_ons.iter().map(PricedAddOn::asking).collect(),
        }
    }
}

/// What is wrong with the lines of a sale, each under its field.
#[derive(Default)]
pub(super) struct Faults {
    errors: InvalidInput,
    changed: bool,
}

impl Faults {
    /// No sale can be so.
    pub(super) fn invalid(&mut self, field: impl Into<String>, message: impl Into<String>) {
        self.errors.add(field.into(), message.into());
    }

    /// It was so when the seller saw it.
    pub(super) fn changed(&mut self, field: impl Into<String>, message: impl Into<String>) {
        self.invalid(field, message);
        self.changed = true;
    }

    pub(super) fn end(mut self) -> laravel::Result<()> {
        if self.errors.is_empty() {
            return Ok(());
        }
        if self.changed {
            self.errors.add("_code", "price_changed");
        }
        Err(self.errors.into())
    }
}

/// Checks every line against the price list and the machines, collecting one error per line.
pub async fn price_lines(
    shop: &Shop,
    lines: &[NewLine],
    made: &Made,
) -> laravel::Result<Vec<Priced>> {
    let mut faults = Faults::default();
    let rows: usize = lines.iter().map(|line| line.add_ons.len()).sum();
    if rows > sale_add_ons::MOST {
        let most = sale_add_ons::MOST;
        faults.invalid("lines", format!("A sale can have up to {most} add-ons."));
        faults.end()?;
        return Ok(Vec::new());
    }
    let families = Families::of(shop.id).await?;
    let mut priced = Vec::with_capacity(lines.len());
    for (i, line) in lines.iter().enumerate() {
        let item_field = format!("lines.{i}.item_id");
        let item = CatalogueItem::find(line.item_id)
            .await?
            .filter(|item| item.shop_id == shop.id);
        let Some(item) = item else {
            faults.invalid(item_field, "Pick an item from the price list.");
            continue;
        };
        if let Some(message) = gone(&item, &families, made)? {
            faults.changed(item_field, message);
            continue;
        }
        let asked = line.asked.unwrap_or_else(|| item.asked_for());
        if let Some((field, message)) = item_asks::misfit(asked, item.kind) {
            faults.invalid(format!("lines.{i}.{field}"), message);
            continue;
        }
        let taken = line.taken.for_asked(asked, line.quantity);
        let with = With {
            item: &item,
            families: &families,
            pieces: line.quantity,
            asked,
            taken: &taken,
            field: format!("lines.{i}.add_ons"),
        };
        let sent: Vec<_> = line.add_ons.iter().enumerate().collect();
        let add_ons = sale_add_ons::check(shop, &with, &sent, made, &mut faults).await?;
        if let Some(add_ons) = &add_ons {
            let single = SingleItems {
                asked,
                pieces: line.quantity,
                add_ons: add_ons.iter().map(PricedAddOn::asking).collect(),
            };
            if let Some((field, message)) = taken.misfit(&single, &item.name) {
                faults.invalid(format!("lines.{i}.{field}"), message);
                continue;
            }
        }
        let unit = Money(line.shown_minor);
        let not_sold = item_ways::not_sold(&item, made).await?;
        if not_sold && !made.waited() {
            faults.changed(item_field, format!("{} is not sold.", item.name));
            continue;
        }
        if not_sold && !made.accepted_despite(HeldReason::UnknownPrice) {
            return Err(unknown_price(shop, &item, unit));
        }
        let mut changed = Vec::new();
        // The owner who accepted a sale of what was Not sold said that it was sold alone.
        if !not_sold && !item_ways::fits(&item, Way::sold_alone, made).await? {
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
                faults.invalid(item_field.clone(), format!("{} has no price.", item.name));
                continue;
            };
            if price.price_minor != unit.0 {
                let shown = unit.format(&shop.currency);
                let now = Money(price.price_minor).format(&shop.currency);
                changed.push(format!("Price changed from {shown} to {now}."));
            }
        }
        let parts = sale_packages::check(&item, line.quantity, &line.parts, &families, made);
        let parts = match parts.await? {
            Ok(parts) => Some(parts),
            Err(Misfit::Unknown) => return Err(unknown_parts(&item)),
            Err(Misfit::Invalid(message)) => {
                faults.invalid(format!("lines.{i}.parts"), message);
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
            faults.changed(item_field.clone(), changed.join(" "));
        }
        let (Some(parts), Some(add_ons)) = (parts, add_ons) else {
            continue;
        };
        for kind in [MachineKind::Washer, MachineKind::Dryer] {
            let mut sold = parts.iter().map(|part| part.item.kind).chain([item.kind]);
            if sold.any(|sold| sold.machine() == Some(kind))
                && let Err(message) = check_machine(shop, kind, made).await?
            {
                faults.invalid(item_field.clone(), message);
            }
        }
        let Some(total) = unit.checked_mul(line.quantity) else {
            faults.invalid(format!("lines.{i}.quantity"), "This quantity is too large.");
            continue;
        };
        priced.push(Priced {
            variant: families.variant(&item),
            quantity: line.quantity,
            unit,
            total,
            item,
            parts,
            asked,
            taken,
            add_ons,
        });
    }
    faults.end()?;
    Ok(priced)
}

/// Why `item` is not sold any more; an error for a sale that waited and has to wait for the owner.
fn gone(item: &CatalogueItem, families: &Families, made: &Made) -> laravel::Result<Option<String>> {
    let message = if families.took_over(item) {
        format!("{} now comes in variants. Pick one.", item.name)
    } else {
        format!("{} is no longer sold.", item.name)
    };
    if !made.waited() {
        return Ok((!item.active).then_some(message));
    }
    if item.dropped_ms.is_some() && !made.accepted_despite(HeldReason::UnknownParts) {
        return Err(Refusal::conflict("unknown_parts", "lines", message));
    }
    Ok(None)
}

pub(super) fn unknown_price(shop: &Shop, item: &CatalogueItem, price: Money) -> laravel::Error {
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
