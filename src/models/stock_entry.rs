//! The stock ledger (spec 010, research R5). Entries are insert-only; units on hand is the sum of
//! an item's deltas, which equals "last count plus entries since" because a count stores its
//! variance as its delta.

use std::collections::HashMap;

use laravel::auth::{Access, policy};
use laravel::db;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::models::{CatalogueItem, Shop, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum StockType {
    Opening,
    StockIn,
    Sold,
    VoidedBack,
    WriteOff,
    Count,
    Reversal,
}

impl StockType {
    /// The owner may reverse these; sold and voided-back stock moves only through a sale void.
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
    pub void_decision_id: Option<Uuid>,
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
        Ok(Self::query()
            .filter(Self::item_id.eq(item))
            .sum::<i64>("delta")
            .await?
            .unwrap_or(0))
    }

    /// Units on hand of every product of `shop` that has stock entries.
    pub async fn on_hand_all(shop: Uuid) -> laravel::Result<HashMap<Uuid, i64>> {
        let rows = db::query!(
            "SELECT item_id, SUM(delta) AS units FROM stock_entries WHERE shop_id = {shop}
             GROUP BY item_id"
        )
        .select_as::<OnHand>()
        .await?;
        Ok(rows.into_iter().map(|r| (r.item_id, r.units)).collect())
    }
}

#[derive(db::FromRow)]
struct OnHand {
    item_id: Uuid,
    units: i64,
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
