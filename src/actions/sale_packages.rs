//! A package in a sale (018 research R4, R5): what the seller saw in it must be a set that the owner
//! made, and the sale keeps its own copy of it.

use std::collections::HashMap;

use laravel::model::create;
use laravel::str::Uuid;

use super::sale_photos::Taken;
use super::single_items::SingleItems;
use super::{Made, item_asks};
use crate::models::queue::followed_in;
use crate::models::{
    AskedFor, CatalogueItem, Families, HeldReason, ItemKind, ItemPrice, PartSet, SaleLine,
    SaleLinePart, SetPart, SoldVariant,
};

/// What the seller saw in one package: a fixed item, or the pick of a choice.
#[derive(Clone, Debug)]
pub struct NewLinePart {
    pub item_id: Uuid,
    pub quantity: i64,
    /// What the seller was asked for with it; None at the Counter: what its item asks for now.
    pub asked: Option<AskedFor>,
    pub taken: Taken,
}

/// A part that passed the check, ready to store.
pub struct PricedPart {
    pub item: CatalogueItem,
    /// Its names, when it is a variant (025).
    pub variant: Option<SoldVariant>,
    pub quantity: i64,
    /// The item's own price at the time of the sale.
    pub unit_price_minor: i64,
    pub choice: Option<String>,
    pub asked: AskedFor,
    pub taken: Taken,
}

/// Why the parts of a line cannot be sold.
pub enum Misfit {
    /// No line of this kind can have these parts.
    Invalid(String),
    /// The owner changed the package since the seller saw it.
    Changed,
    /// The package never had these parts before the sale.
    Unknown,
}

/// Whether `parts` are those of `set`, in its order, with one product of each choice.
pub fn fits(set: &PartSet, parts: &[NewLinePart]) -> bool {
    let same = |(of_set, sold): (&SetPart, &NewLinePart)| {
        of_set.part.quantity == sold.quantity && of_set.has(sold.item_id)
    };
    set.parts.len() == parts.len() && set.parts.iter().zip(parts).all(same)
}

/// The set of `package` from before `ms` that `parts` fit, the newest first.
pub async fn set_before(
    package: Uuid,
    parts: &[NewLinePart],
    ms: i64,
) -> laravel::Result<Option<PartSet>> {
    let sets = PartSet::of([package]).await?.remove(&package);
    let mut sets = sets.unwrap_or_default().into_iter();
    Ok(sets.find(|set| set.from_ms() <= ms && fits(set, parts)))
}

/// What is sold with a line of `quantity` of `item`: nothing more, or the parts of a package.
pub async fn check(
    item: &CatalogueItem,
    quantity: i64,
    parts: &[NewLinePart],
    families: &Families,
    made: &Made,
) -> laravel::Result<Result<Vec<PricedPart>, Misfit>> {
    let invalid = |message: String| Ok(Err(Misfit::Invalid(message)));
    match (item.kind == ItemKind::Package, parts.is_empty()) {
        (false, true) => return Ok(Ok(Vec::new())),
        (false, false) => return invalid("Only a package has other items in it.".to_owned()),
        (true, true) => return invalid(format!("Say what is in {}.", item.name)),
        (true, false) => {}
    }
    let set = if made.waited() {
        let set = set_before(item.id, parts, made.ms).await?;
        if set.is_none() && !made.accepted_despite(HeldReason::UnknownParts) {
            return Ok(Err(Misfit::Unknown));
        }
        set
    } else {
        let present = PartSet::present([item.id]).await?.remove(&item.id);
        let Some(set) = present.filter(|set| fits(set, parts)) else {
            return Ok(Err(Misfit::Changed));
        };
        Some(set)
    };
    let Some(items) = items_of(item, parts).await? else {
        return invalid("Pick an item from the price list.".to_owned());
    };
    let dropped = items.iter().any(|item| item.dropped_ms.is_some());
    if dropped && !made.accepted_despite(HeldReason::UnknownParts) {
        return Ok(Err(Misfit::Unknown));
    }
    // Attended, the price is the present one, whatever the clock says.
    let at = if made.waited() { made.ms } else { i64::MAX };
    let prices = ItemPrice::at(items.iter().map(|i| i.id), at).await?;
    let mut priced = Vec::with_capacity(parts.len());
    for (no, (item, sold)) in items.into_iter().zip(parts).enumerate() {
        let Some(&unit_price_minor) = prices.get(&item.id) else {
            return invalid(format!("{} has no price.", item.name));
        };
        let asked = sold.asked.unwrap_or_else(|| item.asked_for());
        if let Some((_, message)) = item_asks::misfit(asked, item.kind) {
            return invalid(message.to_owned());
        }
        let pieces = quantity * sold.quantity;
        let taken = sold.taken.for_asked(asked, pieces);
        let single = SingleItems::alone(asked, pieces);
        if let Some((_, message)) = taken.misfit(&single, &item.name) {
            return invalid(message);
        }
        priced.push(PricedPart {
            variant: families.variant(&item),
            asked,
            taken,
            choice: set.as_ref().and_then(|set| set.parts[no].part.name.clone()),
            quantity: sold.quantity,
            unit_price_minor,
            item,
        });
    }
    Ok(Ok(priced))
}

/// The items of `parts`, in their order; None when the shop of `package` does not sell one of them
/// alone.
async fn items_of(
    package: &CatalogueItem,
    parts: &[NewLinePart],
) -> laravel::Result<Option<Vec<CatalogueItem>>> {
    let items = CatalogueItem::query()
        .filter(CatalogueItem::id.is_in(parts.iter().map(|p| p.item_id)))
        .filter(CatalogueItem::shop_id.eq(package.shop_id))
        .get()
        .await?;
    let alone = items.into_iter().filter(|i| i.kind != ItemKind::Package);
    let known: HashMap<Uuid, CatalogueItem> = alone.map(|i| (i.id, i)).collect();
    let items = parts.iter().map(|p| known.get(&p.item_id).cloned());
    Ok(items.collect())
}

/// Keeps `parts` with the line of their package.
pub async fn save(line: &SaleLine, parts: &[PricedPart]) -> laravel::Result<Vec<SaleLinePart>> {
    let mut saved = Vec::with_capacity(parts.len());
    for (no, part) in (1..).zip(parts) {
        saved.push(
            create!(SaleLinePart {
                shop_id: line.shop_id,
                sale_line_id: line.id,
                part_no: no,
                item_id: part.item.id,
                item_name: part.item.name.clone(),
                item_kind: part.item.kind,
                quantity: part.quantity,
                unit_price_minor: part.unit_price_minor,
                choice_name: part.choice.clone(),
                variant: part.variant.as_ref().map(SoldVariant::column),
                tracked: part.asked.tracked,
                queue_id: followed_in(line.shop_id, part.asked.tracked, part.asked.queue),
                asks_photo: part.asked.photo,
                no_photo: part.taken.no_photo,
            })
            .await?,
        );
    }
    Ok(saved)
}
