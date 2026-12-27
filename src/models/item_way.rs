//! How an item is sold (024): alone, only as an add-on or only in a choice, and whether one is the
//! most of it. The newest row is the present one, as with `ItemPrice`; an item without a row is sold
//! as a new one of its kind.

use std::cmp::Reverse;
use std::collections::HashMap;

use laravel::model::model;
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::models::{CatalogueItem, ItemKind};

/// Where an item can be bought.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SoldAs {
    /// On its own, and also as an add-on and in a choice.
    #[default]
    Alone,
    /// Only with an item that offers it.
    AddOn,
    /// Only as a pick in a package.
    Choice,
    /// Nowhere: a product that only the shop uses (027). It has no price.
    NotSold,
}

#[model]
pub struct ItemWay {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub item_id: Uuid,
    pub from_ms: i64,
    pub sold: SoldAs,
    /// As an add-on, no more than one with one single item.
    pub one_only: bool,
    pub set_by: Uuid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Way {
    pub sold: SoldAs,
    pub one_only: bool,
}

impl Way {
    /// How an item of `kind` is sold until the owner says something else.
    pub fn start(kind: ItemKind) -> Self {
        Self {
            sold: SoldAs::Alone,
            one_only: kind == ItemKind::Service,
        }
    }

    /// Whether it is sold on its own, a line of a sale.
    pub fn sold_alone(self) -> bool {
        self.sold == SoldAs::Alone
    }

    pub fn is_sold(self) -> bool {
        self.sold != SoldAs::NotSold
    }

    pub fn can_be_add_on(self) -> bool {
        matches!(self.sold, SoldAs::Alone | SoldAs::AddOn)
    }

    /// Whether an item of `kind` can be sold in another way than at the start.
    pub fn settable(kind: ItemKind) -> bool {
        matches!(kind, ItemKind::Product | ItemKind::Service)
    }
}

impl From<&ItemWay> for Way {
    fn from(row: &ItemWay) -> Self {
        Self {
            sold: row.sold,
            one_only: row.one_only,
        }
    }
}

/// How some items are sold and were sold before.
#[derive(Clone, Debug, Default)]
pub struct ItemWays(HashMap<Uuid, Vec<ItemWay>>);

impl ItemWays {
    /// Those of `items`, with one query.
    pub async fn of(items: impl IntoIterator<Item = Uuid>) -> laravel::Result<Self> {
        let mut rows = ItemWay::query()
            .filter(ItemWay::item_id.is_in(items))
            .get()
            .await?;
        rows.sort_by_key(|row| Reverse((row.from_ms, row.id)));
        let mut of_item: HashMap<Uuid, Vec<ItemWay>> = HashMap::new();
        for row in rows {
            of_item.entry(row.item_id).or_default().push(row);
        }
        Ok(Self(of_item))
    }

    pub fn now(&self, item: &CatalogueItem) -> Way {
        self.latest(item.id)
            .map_or_else(|| Way::start(item.kind), Way::from)
    }

    /// The row that counts now; None for an item that never got one.
    pub fn latest(&self, item: Uuid) -> Option<&ItemWay> {
        self.rows(item).first()
    }

    /// Each way that `item` was sold in at some time up to `ms`.
    pub fn until(&self, item: &CatalogueItem, ms: i64) -> Vec<Way> {
        let rows = self.rows(item.id);
        let mut ways: Vec<Way> = rows
            .iter()
            .filter(|row| row.from_ms <= ms)
            .map(Way::from)
            .collect();
        match rows.last() {
            Some(first) if first.from_ms <= item.created_ms => {
                if ways.is_empty() {
                    ways.push(first.into());
                }
            }
            _ => ways.push(Way::start(item.kind)),
        }
        ways
    }

    fn rows(&self, item: Uuid) -> &[ItemWay] {
        self.0.get(&item).map_or(&[], Vec::as_slice)
    }
}
