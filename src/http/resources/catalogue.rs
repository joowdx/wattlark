use laravel::str::Uuid;
use serde::Serialize;

use super::MoneyResource;
use crate::models::{CatalogueItem, ItemKind, ItemPrice, item_picture};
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
    pub active: bool,
    pub price: MoneyResource,
    pub price_from_ms: i64,
    pub unit: Option<String>,
    pub on_hand: Option<i64>,
    pub low_stock: Option<i64>,
    pub low: bool,
}

impl CatalogueRow {
    pub fn new(
        item: CatalogueItem,
        price: ItemPrice,
        on_hand: Option<i64>,
        currency: &str,
    ) -> Self {
        let on_hand = item.kind.stocked().then(|| on_hand.unwrap_or(0));
        Self {
            low: on_hand.is_some_and(|units| item.is_low(units)),
            id: item.id,
            kind: item.kind,
            icon: item.icon,
            colour: item.colour,
            active: item.active,
            price: MoneyResource::new(Money(price.price_minor), currency),
            price_from_ms: price.from_ms,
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
