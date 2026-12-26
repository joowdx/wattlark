//! Items with variants beside a list of items (025 research R12): the list stays one row for each
//! variant, each row says of which item it is, and the variants of an item come together.

use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{CatalogueItem, Families, Family, SoldValue, SoldVariant};

/// An item with variants: its options, and the values of each, in the owner's order.
#[derive(Clone, Debug, Serialize)]
pub struct FamilyResource {
    pub id: Uuid,
    pub name: String,
    pub options: Vec<OptionResource>,
}

#[derive(Clone, Debug, Serialize)]
pub struct OptionResource {
    pub id: Uuid,
    pub name: String,
    pub values: Vec<ValueResource>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ValueResource {
    pub id: Uuid,
    pub name: String,
}

impl From<Family> for FamilyResource {
    fn from(family: Family) -> Self {
        let options = family.options.into_iter().map(|option| OptionResource {
            id: option.option.id,
            name: option.option.name,
            values: option
                .values
                .into_iter()
                .map(|value| ValueResource {
                    id: value.id,
                    name: value.name,
                })
                .collect(),
        });
        Self {
            id: family.item.id,
            name: family.item.name,
            options: options.collect(),
        }
    }
}

impl FamilyResource {
    pub fn list(families: Vec<Family>) -> Vec<Self> {
        families.into_iter().map(Into::into).collect()
    }
}

/// Of a variant: its item, and its value of each option. Nothing of any other item.
#[derive(Clone, Debug, Default, Serialize)]
pub struct VariantResource {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub family: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<Uuid>>,
}

impl VariantResource {
    pub fn new(item: &CatalogueItem, families: &Families) -> Self {
        let family = families.family(item);
        Self {
            family: family.map(|family| family.item.id),
            values: family.map(|_| families.values(item.id).to_vec()),
        }
    }
}

/// The same by name, where no options are listed.
#[derive(Clone, Debug, Default, Serialize)]
pub struct NamedVariant {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub family: Option<FamilyName>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<String>>,
}

#[derive(Clone, Debug, Serialize)]
pub struct FamilyName {
    pub id: Uuid,
    pub name: String,
}

impl FamilyName {
    pub fn of(family: &Family) -> Self {
        Self {
            id: family.item.id,
            name: family.item.name.clone(),
        }
    }
}

impl NamedVariant {
    pub fn new(item: &CatalogueItem, families: &Families) -> Self {
        let Some(variant) = families.variant(item) else {
            return Self::default();
        };
        let values = variant.values.into_iter().map(|of| of.value);
        Self {
            values: Some(values.collect()),
            family: Some(FamilyName {
                id: variant.id,
                name: variant.name,
            }),
        }
    }
}

/// Which variant was sold, by the names of that time.
#[derive(Clone, Debug, Serialize)]
pub struct NamedValues {
    /// Of the item that it is a variant of.
    pub name: String,
    pub values: Vec<SoldValue>,
}

impl From<SoldVariant> for NamedValues {
    fn from(variant: SoldVariant) -> Self {
        Self {
            name: variant.name,
            values: variant.values,
        }
    }
}

impl NamedValues {
    /// From a column `variant`; None for what was sold without one.
    pub fn read(column: Option<&str>) -> Option<Self> {
        SoldVariant::read(column).map(Into::into)
    }
}

/// Puts a list in order by name, a variant under its item in the owner's order.
pub fn sort_by_item<T>(rows: &mut [T], families: &Families, item: impl Fn(&T) -> &CatalogueItem) {
    rows.sort_by_cached_key(|row| families.place(item(row)));
}
