//! Price-list items (003 US2, 010 US2): a name of 1–60 characters, a kind, and a price above zero
//! typed like `60.00` (003 research R3). A product also has a unit of 1–20 characters, the units on
//! the shelf when added, and an optional low-stock level (010 data-model.md catalogue_items.unit,
//! catalogue_items.low_stock); the actions refuse these on other kinds, and an icon or colour (016)
//! that is not one of the item's kind.

use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::{Rule, Rules, Sometimes, ValidatesRequest};

use super::item_packs::PackInput;
use super::item_uses::{LeftOutInput, UseInput, left_out, uses};
use super::item_variants::VariantsInput;
use crate::actions::catalogue_items::{ItemChanges, NewItem};
use crate::actions::item_asks::AskedChanges;
use crate::actions::item_ways::WayChanges;
use crate::actions::package_parts::NewPart;
use crate::models::{Asks, ItemKind, SoldAs};
use crate::rules::Amount;
use crate::support::Money;

#[laravel::input]
pub struct StoreItem {
    #[validate(required, max_length(60))]
    pub name: String,
    #[validate(required)]
    pub kind: ItemKind,
    /// Of an item without variants, as each of those has its own, that is sold.
    #[validate(Amount::positive())]
    pub price: Option<String>,
    #[validate(max_length(20))]
    pub unit: Option<String>,
    #[validate(min_value(0), max_value(1_000_000))]
    pub opening: Option<i64>,
    #[validate(min_value(0), max_value(1_000_000))]
    pub low_stock: Option<i64>,
    /// What a product comes in (027); the action has the rules.
    pub pack: Option<PackInput>,
    pub icon: Option<String>,
    pub colour: Option<i64>,
    /// What its sales ask for (021); the action has its rules.
    pub asks_photo: Option<Asks>,
    pub asks_name: Option<Asks>,
    pub tracked: Option<bool>,
    /// The queue of a service, in place of `tracked` (028).
    pub queue_id: Sometimes<Option<Uuid>>,
    /// How it is sold and what it offers (024); the actions have their rules.
    pub sold: Option<SoldAs>,
    pub one_only: Option<bool>,
    pub add_ons: Option<Vec<Uuid>>,
    /// What it uses each time it is sold (027); the action has the rules.
    pub uses: Option<Vec<UseInput>>,
    /// What is in a package (018); the action has its rules.
    pub parts: Option<Vec<PartInput>>,
    /// What it leaves out of what its parts use (027).
    pub left_out: Option<Vec<LeftOutInput>>,
    /// The options and variants of a product or service (025); the action has their rules.
    pub variants: Option<VariantsInput>,
}

impl ValidatesRequest for StoreItem {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        if self.variants.is_some() || self.sold == Some(SoldAs::NotSold) {
            return Ok(rules);
        }
        Ok(rules.field("price", [Rule::required()]))
    }
}

#[laravel::input]
#[derive(Clone)]
pub struct PartInput {
    /// Of a choice; a fixed part has none.
    pub name: Option<String>,
    pub quantity: i64,
    pub items: Vec<Uuid>,
    /// None while the form has a choice that is not finished.
    pub usual: Option<Uuid>,
}

impl From<PartInput> for NewPart {
    fn from(part: PartInput) -> Self {
        Self {
            name: part.name,
            quantity: part.quantity,
            items: part.items,
            // No item has the nil id, so the check of the parts says what is missing.
            usual: part.usual.unwrap_or_default(),
        }
    }
}

fn parts(sent: Vec<PartInput>) -> Vec<NewPart> {
    sent.into_iter().map(Into::into).collect()
}

impl From<StoreItem> for NewItem {
    fn from(input: StoreItem) -> Self {
        Self {
            name: input.name,
            kind: input.kind,
            price: input.price.and_then(|price| Money::parse(&price)),
            unit: input.unit,
            opening: input.opening,
            low_stock: input.low_stock,
            pack: input.pack.map(Into::into),
            icon: input.icon,
            colour: input.colour,
            asked: AskedChanges {
                photo: input.asks_photo,
                name: input.asks_name,
                tracked: input.tracked,
                queue: input.queue_id.present().copied(),
            },
            way: WayChanges {
                sold: input.sold,
                one_only: input.one_only,
            },
            add_ons: input.add_ons,
            uses: input.uses.map(uses),
            parts: input.parts.map(parts),
            left_out: input.left_out.map(left_out),
        }
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateItem {
    #[validate(required, max_length(60))]
    pub name: Sometimes<String>,
    pub active: Sometimes<bool>,
    #[validate(required_unless(sold, "not_sold"), Amount::positive())]
    pub price: Sometimes<Option<String>>,
    pub kind: Sometimes<ItemKind>,
    #[validate(required, max_length(20))]
    pub unit: Sometimes<String>,
    #[validate(min_value(0), max_value(1_000_000))]
    pub low_stock: Sometimes<Option<i64>>,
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
    pub parts: Sometimes<Vec<PartInput>>,
    pub left_out: Sometimes<Vec<LeftOutInput>>,
}

impl UpdateItem {
    pub fn changes(&self) -> ItemChanges {
        ItemChanges {
            name: self.name.present().cloned(),
            active: self.active.present().copied(),
            price: self
                .price
                .present()
                .and_then(|p| Money::parse(p.as_deref()?)),
            kind: self.kind.present().copied(),
            unit: self.unit.present().cloned(),
            low_stock: self.low_stock.present().copied(),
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
            parts: self.parts.present().cloned().map(parts),
            left_out: self.left_out.present().cloned().map(left_out),
        }
    }
}
