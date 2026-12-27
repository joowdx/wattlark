//! What was taken with each single item of a line (024 research R5): it must be offered with the line's
//! item, no more than one of what is One only, at its price. The sale keeps its own copy of it.

use std::collections::HashMap;

use laravel::model::create;
use laravel::str::Uuid;

use super::sale_photos::Taken;
use super::sale_pricing::{Faults, unknown_price};
use super::single_items::AskingAddOn;
use super::{Made, Refusal, item_asks, item_ways};
use crate::models::queue::followed_in;
use crate::models::{
    AddOns, AskedFor, Asks, CatalogueItem, Families, HeldReason, ItemKind, ItemWays, NoPhoto,
    SaleAddOn, SaleLine, Shop, SoldVariant,
};
use crate::support::Money;

/// The most rows of add-ons in one sale.
pub(super) const MOST: usize = 200;

/// `quantity` of an add-on with one single item, as the seller saw it.
#[derive(Clone, Debug)]
pub struct NewAddOn {
    /// The single item of the line, from 1.
    pub piece: i64,
    pub item_id: Uuid,
    pub quantity: i64,
    pub shown_minor: i64,
    /// What the seller was asked for with it; None at the Counter: what its item asks for now.
    pub asked: Option<AskedFor>,
    /// Why the photo is missing that this requires and the line does not.
    pub no_photo: Option<NoPhoto>,
}

/// An add-on that passed the check, ready to store.
pub struct PricedAddOn {
    /// Its place among those that were sent.
    pub at: usize,
    pub piece: i64,
    pub item: CatalogueItem,
    /// Its names, when it is a variant (025).
    pub variant: Option<SoldVariant>,
    pub quantity: i64,
    pub unit: Money,
    pub total: Money,
    pub asked: AskedFor,
    pub no_photo: Option<NoPhoto>,
}

impl PricedAddOn {
    pub(super) fn asking(&self) -> AskingAddOn {
        AskingAddOn {
            piece: self.piece,
            asked: self.asked,
            no_photo: self.no_photo,
        }
    }
}

/// The line that add-ons are taken with.
pub(super) struct With<'a> {
    pub item: &'a CatalogueItem,
    /// Those of its shop.
    pub families: &'a Families,
    pub pieces: i64,
    /// By the line itself.
    pub asked: AskedFor,
    pub taken: &'a Taken,
    /// Where its add-ons are in what was sent.
    pub field: String,
}

/// Checks what was taken `with` a line; None when `faults` got what is wrong. A sale that waited on a
/// tablet has to fit how things were at some time before it. Each has its place in the field.
pub(super) async fn check(
    shop: &Shop,
    with: &With<'_>,
    add_ons: &[(usize, &NewAddOn)],
    made: &Made,
    faults: &mut Faults,
) -> laravel::Result<Option<Vec<PricedAddOn>>> {
    if add_ons.is_empty() {
        return Ok(Some(Vec::new()));
    }
    if with.item.kind == ItemKind::Product {
        faults.invalid(with.field.clone(), "Nothing can be added to a product.");
        return Ok(None);
    }
    let ids = || add_ons.iter().map(|(_, a)| a.item_id);
    let items = CatalogueItem::query()
        .filter(CatalogueItem::id.is_in(ids()))
        .filter(CatalogueItem::shop_id.eq(shop.id));
    let items = items.get().await?.into_iter();
    let items: HashMap<Uuid, CatalogueItem> = items.map(|i| (i.id, i)).collect();
    let offers = AddOns::of([with.item.id]).await?.remove(&with.item.id);
    let offers = offers.unwrap_or_default();
    let ways = ItemWays::of(ids()).await?;
    let mut priced: Vec<PricedAddOn> = Vec::with_capacity(add_ons.len());
    let mut right = true;
    for &(at, new) in add_ons {
        let field = |name: &str| format!("{}.{at}.{name}", with.field);
        let Some(item) = items.get(&new.item_id) else {
            faults.invalid(field("item_id"), "Pick an item from the price list.");
            right = false;
            continue;
        };
        let twice = |p: &PricedAddOn| p.piece == new.piece && p.item.id == item.id;
        let asked = new.asked.unwrap_or_else(|| item.asked_for());
        let unit = Money(new.shown_minor);
        let wrong = if !(1..=with.pieces).contains(&new.piece) {
            let message = format!("There is no {} {}.", with.item.name, new.piece);
            Some(("piece", message))
        } else if priced.iter().any(twice) {
            Some(("item_id", format!("{} is there twice.", item.name)))
        } else if !matches!(item.kind, ItemKind::Product | ItemKind::Service) {
            Some(("item_id", format!("{} cannot be an add-on.", item.name)))
        } else {
            let misfit = item_asks::misfit(asked, item.kind);
            misfit.map(|(name, message)| (name, message.to_owned()))
        };
        let (Some(total), None) = (unit.checked_mul(new.quantity), &wrong) else {
            let large = || ("quantity", "This quantity is too large.".to_owned());
            let (name, message) = wrong.unwrap_or_else(large);
            faults.invalid(field(name), message);
            right = false;
            continue;
        };
        let Some(no_photo) = reason(with, asked, new) else {
            let message = format!("{} is not without a required photo.", item.name);
            faults.invalid(field("no_photo"), message);
            right = false;
            continue;
        };
        let changed = changed(shop, with, item, new, &offers, &ways, made).await?;
        if !changed.is_empty() {
            faults.changed(field("item_id"), changed.join(" "));
            right = false;
        }
        priced.push(PricedAddOn {
            at,
            piece: new.piece,
            variant: with.families.variant(item),
            item: item.clone(),
            quantity: new.quantity,
            unit,
            total,
            asked,
            no_photo,
        });
    }
    Ok(right.then_some(priced))
}

/// The reason to keep with `new`; None when it cannot have the one it came with. The page may have
/// shown "Skip photo" from before the owner changed the item.
fn reason(with: &With<'_>, asked: AskedFor, new: &NewAddOn) -> Option<Option<NoPhoto>> {
    let needs = asked.photo == Asks::Required && with.asked.photo != Asks::Required;
    match new.no_photo {
        Some(_) if needs && !with.taken.has(new.piece) => Some(new.no_photo),
        None | Some(NoPhoto::Skipped) => Some(None),
        Some(_) => None,
    }
}

/// What changed about `new` since the seller saw it. Of a sale that waited, an error when it never was
/// like that before the sale.
async fn changed(
    shop: &Shop,
    with: &With<'_>,
    item: &CatalogueItem,
    new: &NewAddOn,
    offers: &[AddOns],
    ways: &ItemWays,
    made: &Made,
) -> laravel::Result<Vec<String>> {
    let values = with.families.values(with.item.id);
    let has = |offer: &AddOns| offer.has_for(item.id, values);
    let few = item_ways::right_in(ways, item, |way| !way.one_only || new.quantity == 1, made);
    let (name, taken_with) = (&item.name, &with.item.name);
    if made.waited() {
        let offered =
            item.dropped_ms.is_none() && offers.iter().any(|o| o.set.from_ms <= made.ms && has(o));
        let accepted = made.accepted_despite(HeldReason::UnknownParts);
        if !accepted && !(offered && few) {
            let message =
                format!("{name} was never offered so with {taken_with} before this sale.");
            return Err(Refusal::conflict("unknown_parts", "lines", message));
        }
        let accepted = made.accepted_despite(HeldReason::UnknownPrice);
        if !accepted && !item.had_price(new.shown_minor, made.ms).await? {
            return Err(unknown_price(shop, item, Money(new.shown_minor)));
        }
        return Ok(Vec::new());
    }
    let mut changed = Vec::new();
    let one_now = item.active && ways.now(item).can_be_add_on();
    if !one_now || !offers.first().is_some_and(has) {
        changed.push(format!("{name} is no longer offered with {taken_with}."));
        return Ok(changed);
    }
    if !few {
        changed.push(only_one(name, taken_with));
    }
    match item.current_price().await? {
        Some(price) if price.price_minor == new.shown_minor => {}
        Some(price) => {
            let now = Money(price.price_minor).format(&shop.currency);
            changed.push(format!("{name} is now {now}."));
        }
        None => changed.push(format!("{name} has no price.")),
    }
    Ok(changed)
}

pub(super) fn only_one(name: &str, with: &str) -> String {
    format!("Only one {name} can be taken with one {with}.")
}

/// Keeps `add_ons` with the `line` they were taken with, in the sale that has their money.
pub(super) async fn save(
    sale: Uuid,
    line: &SaleLine,
    add_ons: &[PricedAddOn],
) -> laravel::Result<Vec<SaleAddOn>> {
    let mut saved = Vec::with_capacity(add_ons.len());
    for (place, add_on) in (1..).zip(add_ons) {
        saved.push(
            create!(SaleAddOn {
                shop_id: line.shop_id,
                sale_id: sale,
                sale_line_id: line.id,
                piece: add_on.piece,
                place,
                item_id: add_on.item.id,
                item_name: add_on.item.name.clone(),
                item_kind: add_on.item.kind,
                variant: add_on.variant.as_ref().map(SoldVariant::column),
                quantity: add_on.quantity,
                unit_price_minor: add_on.unit.0,
                tracked: add_on.asked.tracked,
                queue_id: followed_in(line.shop_id, add_on.asked.tracked, add_on.asked.queue),
                asks_photo: add_on.asked.photo,
                no_photo: add_on.no_photo,
            })
            .await?,
        );
    }
    Ok(saved)
}
