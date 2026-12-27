//! An item with variants as the owner's form sends it (025 contracts/owner-web.md). What is wrong
//! with its options and variants is said by the action, beside the field.

use laravel::str::Uuid;
use laravel::validation::Sometimes;

use super::catalogue::StoreItem;
use super::item_packs::PackInput;
use super::item_uses::{UseInput, uses};
use crate::actions::item_asks::AskedChanges;
use crate::actions::item_variants::wanted::{
    Wanted, WantedNotFor, WantedOption, WantedValue, WantedVariant,
};
use crate::actions::item_variants::{FamilyChanges, Shared};
use crate::actions::item_ways::WayChanges;
use crate::models::{Asks, SoldAs};
use crate::rules::Amount;
use crate::support::Money;

#[laravel::input]
#[derive(Clone)]
pub struct VariantsInput {
    pub options: Option<Vec<OptionInput>>,
    pub variants: Option<Vec<VariantInput>>,
    /// For each new option, the place of the value that the present variants have, from 1.
    pub present: Option<Vec<Option<i64>>>,
    /// Missing keeps what is stored.
    pub not_for: Option<Vec<NotForInput>>,
}

#[laravel::input]
#[derive(Clone)]
pub struct OptionInput {
    pub id: Option<Uuid>,
    /// None while it is empty in the form.
    pub name: Option<String>,
    pub values: Option<Vec<ValueInput>>,
}

#[laravel::input]
#[derive(Clone)]
pub struct ValueInput {
    pub id: Option<Uuid>,
    pub name: Option<String>,
}

#[laravel::input]
#[derive(Clone)]
pub struct VariantInput {
    /// The place of one value of each option, from 1.
    pub values: Vec<i64>,
    pub on: bool,
    #[validate(max_value(1_000_000_000))]
    pub price_minor: Option<i64>,
    #[validate(min_value(0), max_value(1_000_000))]
    pub opening: Option<i64>,
    #[validate(min_value(0), max_value(1_000_000))]
    pub low_stock: Option<i64>,
}

/// An add-on that a variant with this value does not have; the places are from 1.
#[laravel::input]
#[derive(Clone)]
pub struct NotForInput {
    pub add_on: Uuid,
    pub option: i64,
    pub value: i64,
}

impl From<VariantsInput> for Wanted {
    fn from(sent: VariantsInput) -> Self {
        let options = sent.options.into_iter().flatten();
        let variants = sent.variants.into_iter().flatten();
        let not_for = |one: NotForInput| WantedNotFor {
            add_on: one.add_on,
            option: one.option,
            value: one.value,
        };
        Self {
            options: options.map(Into::into).collect(),
            variants: variants.map(Into::into).collect(),
            present: sent.present.unwrap_or_default(),
            not_for: sent
                .not_for
                .map(|sent| sent.into_iter().map(not_for).collect()),
            as_stored: false,
        }
    }
}

impl From<OptionInput> for WantedOption {
    fn from(sent: OptionInput) -> Self {
        let values = sent.values.into_iter().flatten().map(|value| WantedValue {
            id: value.id,
            name: value.name.unwrap_or_default(),
        });
        Self {
            id: sent.id,
            name: sent.name.unwrap_or_default(),
            values: values.collect(),
        }
    }
}

impl From<VariantInput> for WantedVariant {
    fn from(sent: VariantInput) -> Self {
        Self {
            values: sent.values,
            on: sent.on,
            price_minor: sent.price_minor,
            opening: sent.opening,
            low_stock: sent.low_stock,
        }
    }
}

/// What the variants of a new item share.
impl From<&StoreItem> for Shared {
    fn from(sent: &StoreItem) -> Self {
        Self {
            name: Some(sent.name.clone()),
            unit: sent.unit.clone(),
            pack: sent.pack.clone().map(|pack| Some(pack.into())),
            icon: sent.icon.clone(),
            colour: sent.colour,
            asked: AskedChanges {
                photo: sent.asks_photo,
                name: sent.asks_name,
                tracked: sent.tracked,
                queue: sent.queue_id.present().copied(),
            },
            way: WayChanges {
                sold: sent.sold,
                one_only: sent.one_only,
            },
            add_ons: sent.add_ons.clone(),
            uses: sent.uses.clone().map(uses),
        }
    }
}

/// The whole item as it should be; what is not sent stays as it is.
#[laravel::input]
#[validate(authenticated)]
pub struct UpdateVariants {
    #[validate(required, max_length(60))]
    pub name: Sometimes<String>,
    /// Retires the item with all its variants, or puts it back.
    pub active: Sometimes<bool>,
    #[validate(required, max_length(20))]
    pub unit: Sometimes<String>,
    pub pack: Sometimes<Option<PackInput>>,
    pub icon: Sometimes<String>,
    pub colour: Sometimes<i64>,
    pub asks_photo: Sometimes<Asks>,
    pub asks_name: Sometimes<Asks>,
    pub tracked: Sometimes<bool>,
    pub queue_id: Sometimes<Option<Uuid>>,
    pub sold: Sometimes<SoldAs>,
    pub one_only: Sometimes<bool>,
    pub add_ons: Sometimes<Vec<Uuid>>,
    pub uses: Sometimes<Vec<UseInput>>,
    /// Null turns them off.
    pub variants: Sometimes<Option<VariantsInput>>,
    /// These two are of the item without variants.
    #[validate(required_unless(sold, "not_sold"), Amount::positive())]
    pub price: Sometimes<Option<String>>,
    #[validate(min_value(0), max_value(1_000_000))]
    pub low_stock: Sometimes<Option<i64>>,
}

impl UpdateVariants {
    pub fn changes(&self) -> FamilyChanges {
        let variants = self.variants.present().cloned();
        FamilyChanges {
            shared: Shared {
                name: self.name.present().cloned(),
                unit: self.unit.present().cloned(),
                pack: self.pack.present().cloned().map(|p| p.map(Into::into)),
                icon: self.icon.present().cloned(),
                colour: self.colour.present().copied(),
                asked: AskedChanges {
                    photo: self.asks_photo.present().copied(),
                    name: self.asks_name.present().copied(),
                    tracked: self.tracked.present().copied(),
                    queue: self.queue_id.present().copied(),
                },
                way: WayChanges {
                    sold: self.sold.present().copied(),
                    one_only: self.one_only.present().copied(),
                },
                add_ons: self.add_ons.present().cloned(),
                uses: self.uses.present().cloned().map(uses),
            },
            active: self.active.present().copied(),
            variants: variants.map(|sent| sent.map(Into::into)),
            price: self
                .price
                .present()
                .and_then(|p| Money::parse(p.as_deref()?)),
            low_stock: self.low_stock.present().copied(),
        }
    }
}
