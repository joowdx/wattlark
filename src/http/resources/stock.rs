//! Stock shapes for the app and the owner's screens (010 attendant-api.md "Shapes", `GET /stock`).

use std::collections::{HashMap, HashSet};

use laravel::str::Uuid;
use serde::Serialize;

use super::NamedVariant;
use super::families::sort_by_item;
use crate::models::{
    CatalogueItem, Families, ItemWays, Pack, Shop, SoldAs, StockEntry, StockType, WriteOffReason,
};

#[derive(Serialize)]
pub struct StockEntryResource {
    pub id: Uuid,
    pub item_id: Uuid,
    #[serde(rename = "type")]
    pub kind: StockType,
    pub delta: i64,
    pub counted: Option<i64>,
    pub expected: Option<i64>,
    pub reason: Option<WriteOffReason>,
    pub note: Option<String>,
    pub sale_id: Option<Uuid>,
    pub void_decision_id: Option<Uuid>,
    pub reverses_id: Option<Uuid>,
    pub ts_ms: i64,
}

impl From<&StockEntry> for StockEntryResource {
    fn from(e: &StockEntry) -> Self {
        Self {
            id: e.id,
            item_id: e.item_id,
            kind: e.r#type,
            delta: e.delta,
            counted: e.counted,
            expected: e.expected,
            reason: e.reason,
            note: e.note.clone(),
            sale_id: e.sale_id,
            void_decision_id: e.void_decision_id,
            reverses_id: e.reverses_id,
            ts_ms: e.ts_ms,
        }
    }
}

/// What one submission stored and the units now on hand of each product it touched.
#[derive(Serialize)]
pub struct StockSubmission {
    pub entries: Vec<StockEntryResource>,
    pub on_hand: HashMap<Uuid, i64>,
}

impl StockSubmission {
    pub async fn new(shop: Uuid, entries: &[StockEntry]) -> laravel::Result<Self> {
        let all = StockEntry::on_hand_all(shop).await?;
        let on_hand = entries
            .iter()
            .map(|e| (e.item_id, all.get(&e.item_id).copied().unwrap_or(0)))
            .collect();
        Ok(Self {
            entries: entries.iter().map(Into::into).collect(),
            on_hand,
        })
    }
}

/// One product on the stock list (AS6-1).
#[derive(Serialize)]
pub struct StockRow {
    pub id: Uuid,
    pub name: String,
    pub unit: Option<String>,
    pub icon: Option<String>,
    pub colour: Option<i64>,
    pub low_stock: Option<i64>,
    pub on_hand: i64,
    pub low: bool,
    pub below_zero: bool,
    pub sold: SoldAs,
    pub pack: Option<Pack>,
    pub last_count_ms: Option<i64>,
    #[serde(flatten)]
    pub variant: NamedVariant,
}

impl StockRow {
    /// The shop's active products by name.
    pub async fn active(shop: &Shop) -> laravel::Result<Vec<Self>> {
        Self::load(shop, |item, _| item.active).await
    }

    /// The active products, and after them the retired ones that still have units (AS2-5).
    pub async fn active_or_left(shop: &Shop) -> laravel::Result<Vec<Self>> {
        Self::load(shop, |item, units| item.active || units != 0).await
    }

    async fn load(
        shop: &Shop,
        listed: impl Fn(&CatalogueItem, i64) -> bool,
    ) -> laravel::Result<Vec<Self>> {
        let on_hand = StockEntry::on_hand_all(shop.id).await?;
        let last_counts = last_counts(shop.id).await?;
        let families = Families::of(shop.id).await?;
        let mut products = CatalogueItem::query()
            .filter(CatalogueItem::listed(shop.id))
            .get()
            .await?;
        sort_by_item(&mut products, &families, |item| item);
        let ways = ItemWays::of(products.iter().map(|item| item.id)).await?;
        // Retired ones come last, but a variant stays with an item on sale.
        let on_sale = products.iter().filter(|item| item.active);
        let on_sale: HashSet<Uuid> = on_sale.filter_map(|item| item.family_id).collect();
        products.sort_by_key(|item| {
            !item.active
                && item
                    .family_id
                    .is_none_or(|family| !on_sale.contains(&family))
        });
        Ok(products
            .into_iter()
            .filter(|item| item.kind.stocked())
            .map(|item| {
                let units = on_hand.get(&item.id).copied().unwrap_or(0);
                (item, units)
            })
            .filter(|(item, units)| listed(item, *units))
            .map(|(item, units)| Self {
                variant: NamedVariant::new(&item, &families),
                low: item.active && item.is_low(units),
                below_zero: units < 0,
                sold: ways.now(&item).sold,
                pack: item.pack(),
                last_count_ms: last_counts.get(&item.id).copied(),
                on_hand: units,
                id: item.id,
                name: item.name,
                unit: item.unit,
                icon: item.icon,
                colour: item.colour,
                low_stock: item.low_stock,
            })
            .collect())
    }
}

/// The latest count per product that was not reversed.
async fn last_counts(shop: Uuid) -> laravel::Result<HashMap<Uuid, i64>> {
    let entries = StockEntry::query()
        .filter(StockEntry::shop_id.eq(shop))
        .filter(StockEntry::r#type.is_in([StockType::Count, StockType::Reversal]))
        .get()
        .await?;
    let reversed: HashSet<Uuid> = entries.iter().filter_map(|e| e.reverses_id).collect();
    let mut last = HashMap::new();
    for e in entries
        .iter()
        .filter(|e| e.r#type == StockType::Count && !reversed.contains(&e.id))
    {
        let ts = last.entry(e.item_id).or_insert(e.ts_ms);
        *ts = (*ts).max(e.ts_ms);
    }
    Ok(last)
}
