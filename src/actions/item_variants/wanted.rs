//! An item with variants as the owner wants it: what the form sends, or what is there now.

use laravel::str::Uuid;

use crate::models::{CatalogueItem, Families, Family, ItemPrice};

/// The options of an item and its variants, as they should be.
#[derive(Clone, Debug, Default)]
pub struct Wanted {
    pub options: Vec<WantedOption>,
    /// A combination that is not named here is off.
    pub variants: Vec<WantedVariant>,
    /// For each new option, the place of the value that the present variants have, from 1.
    pub present: Vec<Option<i64>>,
    /// What add-on is not for which value; `None` keeps what is stored.
    pub not_for: Option<Vec<WantedNotFor>>,
    /// The owner changes only what the variants share.
    pub as_stored: bool,
}

/// Places from 1.
#[derive(Clone, Copy, Debug)]
pub struct WantedNotFor {
    pub add_on: Uuid,
    pub option: i64,
    pub value: i64,
}

/// An option or a value without an id is new; one with an id keeps its past under a new name.
#[derive(Clone, Debug)]
pub struct WantedOption {
    pub id: Option<Uuid>,
    pub name: String,
    pub values: Vec<WantedValue>,
}

#[derive(Clone, Debug)]
pub struct WantedValue {
    pub id: Option<Uuid>,
    pub name: String,
}

#[derive(Clone, Debug)]
pub struct WantedVariant {
    /// The place of one value of each option, from 1.
    pub values: Vec<i64>,
    pub on: bool,
    pub price_minor: Option<i64>,
    /// The units on the shelf, for a variant that is new.
    pub opening: Option<i64>,
    pub low_stock: Option<i64>,
}

impl Wanted {
    /// The variants of `family` as they are, for a change of what they share.
    pub(super) fn as_now(
        family: &Family,
        families: &Families,
        rows: &[(CatalogueItem, Option<ItemPrice>)],
    ) -> Self {
        let options = family.options.iter().map(|stored| WantedOption {
            id: Some(stored.option.id),
            name: stored.option.name.clone(),
            values: stored
                .values
                .iter()
                .map(|value| WantedValue {
                    id: Some(value.id),
                    name: value.name.clone(),
                })
                .collect(),
        });
        let place = |id: &Uuid| family.value(*id).map(|value| value.place);
        let variants = rows.iter().map(|(item, price)| WantedVariant {
            values: families.values(item.id).iter().filter_map(place).collect(),
            on: item.active || item.retired_with_item,
            price_minor: price.as_ref().map(|price| price.price_minor),
            opening: None,
            low_stock: item.low_stock,
        });
        Self {
            options: options.collect(),
            variants: variants.collect(),
            present: Vec::new(),
            not_for: None,
            as_stored: true,
        }
    }
}
