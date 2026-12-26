//! What never was as a held sale has it: a price, the parts of a package, or how an item was taken
//! (018, 024), or an item that is now sold in variants (025).

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::MoneyResource;
use super::held_records::money;
use crate::actions::sale_packages;
use crate::actions::sales::{NewLine, NewSale};
use crate::models::{AddOns, CatalogueItem, Families, ItemWays, Shop, Way};

type Items = HashMap<Uuid, CatalogueItem>;

#[derive(Debug, Serialize)]
pub struct WrongPrice {
    pub item: String,
    pub price: MoneyResource,
}

#[derive(Debug, Serialize)]
pub struct WrongParts {
    pub item: String,
    pub why: Misfit,
    /// The item of the line, for an add-on.
    pub taken_with: Option<String>,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Misfit {
    /// A package never had these parts.
    Parts,
    /// It never was sold on its own.
    Alone,
    /// It never was offered with the item, or not so many of it.
    Offer,
    /// Its item has variants now, and nobody said which one this was.
    Variants,
}

/// The first item of `sale` that never had its price before `ms`.
pub(super) async fn wrong_price(
    shop: &Shop,
    items: &Items,
    sale: &NewSale,
    ms: i64,
) -> laravel::Result<Option<WrongPrice>> {
    let mut shown = Vec::new();
    for line in &sale.lines {
        shown.push((line.item_id, line.shown_minor));
        shown.extend(line.add_ons.iter().map(|a| (a.item_id, a.shown_minor)));
    }
    for (item, price) in shown {
        let Some(item) = items.get(&item) else {
            continue;
        };
        if !item.had_price(price, ms).await? {
            return Ok(Some(WrongPrice {
                item: item.name.clone(),
                price: money(price, shop),
            }));
        }
    }
    Ok(None)
}

/// The first item of `sale` that never was sold so before `ms`.
pub(super) async fn wrong_parts(
    shop: Uuid,
    items: &Items,
    sale: &NewSale,
    ms: i64,
) -> laravel::Result<Option<WrongParts>> {
    if let Some(item) = dropped(items, sale) {
        return Ok(Some(WrongParts {
            item: item.name.clone(),
            why: Misfit::Variants,
            taken_with: None,
        }));
    }
    let families = Families::of(shop).await?;
    let ways = ItemWays::of(items.keys().copied()).await?;
    let offers = AddOns::of(sale.lines.iter().map(|l| l.item_id)).await?;
    for line in &sale.lines {
        let Some(item) = items.get(&line.item_id) else {
            continue;
        };
        let wrong = |why| WrongParts {
            item: item.name.clone(),
            why,
            taken_with: None,
        };
        if !ways.until(item, ms).into_iter().any(Way::sold_alone) {
            return Ok(Some(wrong(Misfit::Alone)));
        }
        let packed = !line.parts.is_empty();
        if packed
            && sale_packages::set_before(item.id, &line.parts, ms)
                .await?
                .is_none()
        {
            return Ok(Some(wrong(Misfit::Parts)));
        }
        let offers = offers.get(&item.id).map_or(&[][..], Vec::as_slice);
        if let Some(add_on) =
            never_offered(items, line, offers, families.values(item.id), &ways, ms)
        {
            return Ok(Some(WrongParts {
                item: add_on.name.clone(),
                why: Misfit::Offer,
                taken_with: Some(item.name.clone()),
            }));
        }
    }
    Ok(None)
}

fn dropped<'a>(items: &'a Items, sale: &NewSale) -> Option<&'a CatalogueItem> {
    let sold = sale.lines.iter().flat_map(|line| {
        let add_ons = line.add_ons.iter().map(|a| a.item_id);
        add_ons.chain([line.item_id])
    });
    let mut known = sold.filter_map(|id| items.get(&id));
    known.find(|item| item.dropped_ms.is_some())
}

fn never_offered<'a>(
    items: &'a Items,
    line: &NewLine,
    offers: &[AddOns],
    values: &[Uuid],
    ways: &ItemWays,
    ms: i64,
) -> Option<&'a CatalogueItem> {
    let sent = line.add_ons.iter();
    let known = sent.filter_map(|a| Some((items.get(&a.item_id)?, a.quantity)));
    let mut known = known.filter(|(item, quantity)| {
        let mut before = offers.iter().filter(|o| o.set.from_ms <= ms);
        let offered = before.any(|o| o.has_for(item.id, values));
        let mut ways = ways.until(item, ms).into_iter();
        !(offered && ways.any(|way| !way.one_only || *quantity == 1))
    });
    known.next().map(|(item, _)| item)
}
