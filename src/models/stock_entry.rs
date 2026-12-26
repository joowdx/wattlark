//! The stock ledger (spec 010, research R5). Entries are insert-only; units on hand is an item's
//! last count plus the entries made since (`services/stock_figures.rs`).

use std::collections::HashMap;

use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::models::{CatalogueItem, Shop, User};
use crate::services::stock_figures;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum StockType {
    Opening,
    StockIn,
    Sold,
    /// Taken by a service of a sale, which only warns when it is too much (027).
    Used,
    VoidedBack,
    WriteOff,
    Count,
    Reversal,
}

impl StockType {
    /// The owner may reverse these; sold, used and voided-back stock moves only through a sale void.
    pub fn reversible(self) -> bool {
        matches!(
            self,
            Self::Opening | Self::StockIn | Self::WriteOff | Self::Count
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum WriteOffReason {
    Damaged,
    Expired,
    ShopUse,
    Other,
}

#[model]
pub struct StockEntry {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub item_id: Uuid,
    #[serde(rename = "type")]
    pub r#type: StockType,
    pub delta: i64,
    pub counted: Option<i64>,
    pub expected: Option<i64>,
    pub reason: Option<WriteOffReason>,
    pub note: Option<String>,
    pub sale_id: Option<Uuid>,
    /// The part of the sale's package that the units left in; only for `Sold`.
    pub sale_part_id: Option<Uuid>,
    /// The add-on of the sale that the units were; only for `Sold` (024).
    pub sale_add_on_id: Option<Uuid>,
    /// The item of the sale that used the units, and its name when it was sold; only for `Used`.
    pub used_by_id: Option<Uuid>,
    pub used_by_name: Option<String>,
    pub void_decision_id: Option<Uuid>,
    /// The entry that a void puts back; None in a void from before 027.
    pub puts_back_id: Option<Uuid>,
    pub reverses_id: Option<Uuid>,
    pub submit_key: Option<String>,
    pub line_no: Option<i64>,
    pub recorded_by: Uuid,
    pub phone_id: Option<Uuid>,
    pub ts_ms: i64,
    pub arrived_ms: i64,
    pub time_certain: bool,

    #[belongs_to]
    pub shop: BelongsTo<Shop>,
    #[belongs_to]
    pub item: BelongsTo<CatalogueItem>,
    #[belongs_to(foreign_key = "recorded_by")]
    pub recorder: BelongsTo<User>,
}

impl StockEntry {
    /// Units of `item` on hand now.
    pub async fn on_hand(item: Uuid) -> laravel::Result<i64> {
        let mut entries = Self::query().filter(Self::item_id.eq(item)).get().await?;
        stock_figures::in_order(&mut entries);
        Ok(stock_figures::changes(&entries).values().sum())
    }

    /// Units on hand of every product of `shop` that has stock entries.
    pub async fn on_hand_all(shop: Uuid) -> laravel::Result<HashMap<Uuid, i64>> {
        stock_figures::on_hand(shop).await
    }
}

#[factory(StockEntry)]
pub struct StockEntryFactory;

impl StockEntryFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<StockEntry> {
        let now = crate::support::now_ms();
        create!(StockEntry {
            shop: Shop::factory(),
            item: CatalogueItem::factory().product("sachet"),
            r#type: StockType::StockIn,
            delta: 10,
            recorder: User::factory(),
            ts_ms: now,
            arrived_ms: now,
            time_certain: true,
        })
    }

    /// An opening balance of `units`.
    pub fn opening(self, units: i64) -> Self {
        self.state(move |entry, _| entry.r#type(StockType::Opening).delta(units))
    }
}

/// Who may write and reverse stock entries (data-model.md "Policies"). An attendant reaches only
/// the products of their own shop, and only through an app session.
pub struct StockEntryPolicy;

#[policy]
impl StockEntryPolicy {
    pub fn record(user: &User, item: &CatalogueItem) -> Access {
        let own_shop = user.is_attendant() && user.shop_id == Some(item.shop_id);
        if item.kind.stocked() && (user.is_owner() || own_shop) {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn reverse(user: &User, entry: &StockEntry) -> Access {
        if user.is_owner() && entry.r#type.reversible() {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
