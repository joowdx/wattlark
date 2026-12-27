//! What never was as a held sale has it: a price, the parts of a package, or how an item was taken
//! (018, 024), or an item that is now sold in variants (025) or was deleted (030).

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::MoneyResource;
use super::held_records::money;
use crate::actions::sale_add_ons::NewAddOn;
use crate::actions::sale_packages;
use crate::actions::sales::NewSale;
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
    /// The owner deleted it.
    Deleted,
}

/// The first item of `shown` that never had its price before `ms`.
pub(super) async fn wrong_price(
    shop: &Shop,
    items: &Items,
    shown: Vec<(Uuid, i64)>,
    ms: i64,
) -> laravel::Result<Option<WrongPrice>> {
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
    let families = Families::of(shop).await?;
    let sold = sale.lines.iter().flat_map(|line| {
        let add_ons = line.add_ons.iter().map(|a| a.item_id);
        let parts = line.parts.iter().map(|p| p.item_id);
        add_ons.chain(parts).chain([line.item_id])
    });
    if let Some(wrong) = dropped(items, &families, sold) {
        return Ok(Some(wrong));
    }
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
        let values = families.values(item.id);
        let wrong = never_offered(items, item, &line.add_ons, offers, values, &ways, ms);
        if wrong.is_some() {
            return Ok(wrong);
        }
    }
    Ok(None)
}

/// The first of the items `sold` that went: it has variants now and is none of them, or was deleted.
fn dropped(
    items: &Items,
    families: &Families,
    sold: impl IntoIterator<Item = Uuid>,
) -> Option<WrongParts> {
    let mut known = sold.into_iter().filter_map(|id| items.get(&id));
    let item = known.find(|item| item.dropped_ms.is_some())?;
    let varied = families.family(item).is_some() || families.took_over(item);
    Some(WrongParts {
        item: item.name.clone(),
        why: if varied {
            Misfit::Variants
        } else {
            Misfit::Deleted
        },
        taken_with: None,
    })
}

/// The first of what was `added` to items that never was offered with it before `ms`.
pub(super) async fn wrong_offer(
    shop: Uuid,
    items: &Items,
    added: &[(Uuid, NewAddOn)],
    ms: i64,
) -> laravel::Result<Option<WrongParts>> {
    let families = Families::of(shop).await?;
    let sold = added.iter().map(|(_, add_on)| add_on.item_id);
    if let Some(wrong) = dropped(items, &families, sold) {
        return Ok(Some(wrong));
    }
    let ways = ItemWays::of(items.keys().copied()).await?;
    let offers = AddOns::of(added.iter().map(|(with, _)| *with)).await?;
    let mut wrong = added.iter().filter_map(|(with, add_on)| {
        let offers = offers.get(with).map_or(&[][..], Vec::as_slice);
        let (add_on, values) = (std::slice::from_ref(add_on), families.values(*with));
        never_offered(items, items.get(with)?, add_on, offers, values, &ways, ms)
    });
    Ok(wrong.next())
}

fn never_offered(
    items: &Items,
    with: &CatalogueItem,
    add_ons: &[NewAddOn],
    offers: &[AddOns],
    values: &[Uuid],
    ways: &ItemWays,
    ms: i64,
) -> Option<WrongParts> {
    let sent = add_ons.iter();
    let known = sent.filter_map(|a| Some((items.get(&a.item_id)?, a.quantity)));
    let mut known = known.filter(|(item, quantity)| {
        let mut before = offers.iter().filter(|o| o.set.from_ms <= ms);
        let offered = before.any(|o| o.has_for(item.id, values));
        let mut ways = ways.until(item, ms).into_iter();
        !(offered && ways.any(|way| !way.one_only || *quantity == 1))
    });
    known.next().map(|(item, _)| WrongParts {
        item: item.name.clone(),
        why: Misfit::Offer,
        taken_with: Some(with.name.clone()),
    })
}
