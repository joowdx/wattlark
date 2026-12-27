use std::collections::{BTreeMap, HashMap};

use laravel::str::Uuid;
use serde::Serialize;

use super::item_uses::{ItemUses, LeftOutPart, NamedUse, UserOfProduct};
use super::{MoneyResource, OfferResource, VariantResource};
use crate::models::{
    Asks, CatalogueItem, ItemKind, ItemPrice, Pack, PartSet, SetPart, item_picture,
};
use crate::services::item_usage::ItemUsage;
use crate::services::offers::Offers;
use crate::support::Money;

/// A row of the `Catalogue` page (003 contracts/ui-props.md); a product adds its unit, units on
/// hand and low-stock level (010 US2).
#[derive(Debug, Serialize)]
pub struct CatalogueRow {
    pub id: Uuid,
    pub name: String,
    pub kind: ItemKind,
    pub icon: Option<String>,
    pub colour: Option<i64>,
    pub asks_photo: Asks,
    pub asks_name: Asks,
    pub tracked: bool,
    /// The queue that a service goes to (028).
    pub queue_id: Option<Uuid>,
    pub active: bool,
    /// A variant that comes back when its item is put back (025).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub retired_with_item: bool,
    /// Whether it was ever sold, and whether it was, or something offers it or has it in it (025).
    pub was_sold: bool,
    pub in_use: bool,
    /// Whether no sale has it, so that it can be deleted, and what then has it no more (030).
    pub never_sold: bool,
    pub goes_from: Vec<String>,
    /// None for a product that is Not sold (027).
    pub price: Option<MoneyResource>,
    pub price_from_ms: Option<i64>,
    pub unit: Option<String>,
    pub on_hand: Option<i64>,
    pub low_stock: Option<i64>,
    /// What it comes in (027).
    pub pack: Option<Pack>,
    pub low: bool,
    #[serde(flatten)]
    pub offer: OfferResource<Uuid>,
    /// The values that an add-on is not for, by its id (025).
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub not_for: BTreeMap<Uuid, Vec<Uuid>>,
    #[serde(flatten)]
    pub variant: VariantResource,
    /// The names of the items on sale that offer it, and of the packages with it in a choice.
    pub offered_by: Vec<String>,
    pub picked_in: Vec<String>,
    /// What one sold uses, and for a product the items on sale that use it (027).
    pub uses: Vec<NamedUse>,
    pub used_by: Vec<UserOfProduct>,
    /// Of a package, what it leaves out of what its parts use (027).
    pub left_out: Vec<LeftOutPart>,
    /// What is in a package now; not on the other kinds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parts: Option<Vec<PartResource>>,
}

/// One part of a package: a fixed item, or a choice with a name (018).
#[derive(Clone, Debug, Serialize)]
pub struct PartResource {
    pub quantity: i64,
    pub name: Option<String>,
    pub items: Vec<Uuid>,
    pub usual: Option<Uuid>,
    /// The queue of its item; of the usual one, or none, when there is a choice (028).
    pub queue_id: Option<Uuid>,
}

impl PartResource {
    fn new(part: SetPart, queues: &HashMap<Uuid, Option<Uuid>>) -> Self {
        let only = match part.items.as_slice() {
            [one] => Some(one.item_id),
            _ => part.usual(),
        };
        Self {
            queue_id: only.and_then(|item| *queues.get(&item)?),
            usual: part.usual(),
            items: part.items.iter().map(|i| i.item_id).collect(),
            quantity: part.part.quantity,
            name: part.part.name,
        }
    }
}

impl PartResource {
    /// What is now in each package of `items`; the products of a choice in the order of `items`.
    pub async fn of_packages<'a>(
        items: impl Iterator<Item = &'a CatalogueItem> + Clone,
    ) -> laravel::Result<HashMap<Uuid, Vec<Self>>> {
        let place: HashMap<Uuid, usize> = items.clone().map(|i| i.id).zip(0..).collect();
        let queues = items.clone().map(|i| (i.id, i.queue())).collect();
        let packages = items.filter(|i| i.kind == ItemKind::Package);
        let sets = PartSet::present(packages.map(|i| i.id)).await?;
        let of_set = |set: PartSet| -> Vec<Self> {
            let mut parts: Vec<Self> = set
                .parts
                .into_iter()
                .map(|part| Self::new(part, &queues))
                .collect();
            for part in &mut parts {
                part.items.sort_by_key(|id| place.get(id));
            }
            parts
        };
        Ok(sets
            .into_iter()
            .map(|(id, set)| (id, of_set(set)))
            .collect())
    }
}

impl CatalogueRow {
    pub fn new(
        item: CatalogueItem,
        price: Option<ItemPrice>,
        on_hand: Option<i64>,
        parts: Option<Vec<PartResource>>,
        (offers, usage, uses): (&Offers, &ItemUsage, &ItemUses),
        currency: &str,
    ) -> Self {
        // An item with variants is said once.
        let names = |of: Vec<&CatalogueItem>| {
            let families = &offers.families;
            let mut names: Vec<String> = Vec::new();
            for item in of {
                let name = families.family(item).map_or(&item.name, |f| &f.item.name);
                names.push(name.clone());
            }
            names.dedup();
            names
        };
        let own = names(vec![&item]);
        let mut goes_from = usage.offered_or_used_by(item.id);
        goes_from.retain(|name| !own.contains(name));
        let offer = OfferResource::with(&item, offers, |add_on| add_on);
        let not_for = offer.add_ons.iter().flatten();
        let not_for = not_for.map(|add_on| (*add_on, offers.not_for(&item, *add_on)));
        let on_hand = item.kind.stocked().then(|| on_hand.unwrap_or(0));
        Self {
            parts,
            not_for: not_for.filter(|(_, of)| !of.is_empty()).collect(),
            offer: offer.clone(),
            variant: VariantResource::new(&item, &offers.families),
            offered_by: names(offers.offering(item.id)),
            picked_in: names(offers.picking(item.id)),
            uses: uses.uses(item.id),
            used_by: uses.used_by(item.id),
            left_out: uses.left_out(item.id),
            pack: item.pack(),
            low: on_hand.is_some_and(|units| item.is_low(units)),
            queue_id: item.queue(),
            id: item.id,
            kind: item.kind,
            icon: item.icon,
            colour: item.colour,
            asks_photo: item.asks_photo,
            asks_name: item.asks_name,
            tracked: item.tracked,
            active: item.active,
            retired_with_item: item.retired_with_item,
            was_sold: usage.was_sold(item.id),
            in_use: usage.was_sold(item.id) || usage.has_places(item.id),
            never_sold: usage.never_sold(item.id),
            goes_from,
            price: price
                .as_ref()
                .map(|price| MoneyResource::new(Money(price.price_minor), currency)),
            price_from_ms: price.map(|price| price.from_ms),
            on_hand,
            low_stock: item.low_stock,
            unit: item.unit,
            name: item.name,
        }
    }
}

/// The icons and colours the item form offers, in the order shown (016 contracts/routes.md).
#[derive(Debug, Serialize)]
pub struct PictureChoices {
    pub icons: IconChoices,
    pub colours: Vec<ColourChoice>,
}

#[derive(Debug, Serialize)]
pub struct IconChoices {
    pub service: Vec<IconChoice>,
    pub product: Vec<IconChoice>,
}

#[derive(Debug, Serialize)]
pub struct IconChoice {
    pub icon: &'static str,
    pub name: &'static str,
}

#[derive(Debug, Serialize)]
pub struct ColourChoice {
    pub colour: i64,
    pub name: &'static str,
}

impl PictureChoices {
    pub fn all() -> Self {
        let icons = |kind| {
            let icons = item_picture::icons(kind).iter();
            icons
                .map(|&(icon, name)| IconChoice { icon, name })
                .collect()
        };
        Self {
            icons: IconChoices {
                service: icons(ItemKind::Service),
                product: icons(ItemKind::Product),
            },
            colours: item_picture::colours()
                .map(|(colour, name)| ColourChoice { colour, name })
                .collect(),
        }
    }
}
