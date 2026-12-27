//! The owner's page of one product's stock (010 AS6-2): each entry with what it was for, and what
//! each item used of it (027 US5).

use std::collections::{HashMap, HashSet};

use laravel::str::Uuid;
use serde::Serialize;

use super::{StockEntryResource, sale_urls};
use crate::models::{
    CatalogueItem, ItemKind, Phone, SaleAddOn, SaleLinePart, Shop, StockEntry, User,
};
use crate::services::stock_reports::StockReport;

#[derive(Serialize)]
pub struct StockEntryRow {
    pub entry: UsedEntry,
    pub arrived_ms: i64,
    pub time_certain: bool,
    /// A count's difference as worked out now; `entry.delta` is the one when counted.
    pub variance: Option<i64>,
    pub recorded_by: Option<String>,
    /// The package that it was sold in, and the item that it was an add-on of.
    pub package: Option<String>,
    pub with: Option<String>,
    pub sale_url: Option<String>,
    pub device: Option<String>,
    pub reversed: bool,
    pub reversible: bool,
}

/// An entry with the item that used what it took, or what it puts back.
#[derive(Serialize)]
pub struct UsedEntry {
    #[serde(flatten)]
    pub entry: StockEntryResource,
    pub used_by_id: Option<Uuid>,
    pub used_by_name: Option<String>,
}

impl StockEntryRow {
    /// Those of `report`, the newest first.
    pub async fn of(report: &StockReport, shop: &Shop) -> laravel::Result<Vec<Self>> {
        let entries = &report.entries;
        let reversed: HashSet<Uuid> = entries.iter().filter_map(|e| e.reverses_id).collect();
        let people: HashSet<Uuid> = entries.iter().map(|e| e.recorded_by).collect();
        let people = User::names(people).await?;
        let devices: HashSet<Uuid> = entries.iter().filter_map(|e| e.phone_id).collect();
        let devices = Phone::names(devices).await?;
        let packages = SaleLinePart::packages(entries.iter().filter_map(|e| e.sale_part_id));
        let packages = packages.await?;
        let sold_with = SaleAddOn::with(entries.iter().filter_map(|e| e.sale_add_on_id)).await?;
        let sales: HashSet<Uuid> = entries.iter().filter_map(|e| e.sale_id).collect();
        let urls = sale_urls::of(sales.into_iter().collect(), shop).await?;
        let named = |names: &HashMap<Uuid, String>, id: Option<Uuid>| names.get(&id?).cloned();
        let row = |e: &StockEntry| {
            let user = report.users.get(&e.id);
            let reversed = reversed.contains(&e.id);
            Self {
                entry: UsedEntry {
                    entry: e.into(),
                    used_by_id: user.map(|user| user.id),
                    used_by_name: user.map(|user| user.name.clone()),
                },
                arrived_ms: e.arrived_ms,
                time_certain: e.time_certain,
                variance: e
                    .counted
                    .filter(|_| !reversed)
                    .map(|_| report.changes[&e.id]),
                recorded_by: named(&people, Some(e.recorded_by)),
                package: named(&packages, e.sale_part_id),
                with: named(&sold_with, e.sale_add_on_id),
                sale_url: named(&urls, e.sale_id),
                device: named(&devices, e.phone_id),
                reversed,
                reversible: e.r#type.reversible(),
            }
        };
        Ok(entries.iter().rev().map(row).collect())
    }
}

/// What one item used of a product over the days, and what voids put back of it.
#[derive(Serialize)]
pub struct StockUse {
    pub item_id: Uuid,
    pub name: String,
    pub kind: ItemKind,
    pub icon: Option<String>,
    pub colour: Option<i64>,
    pub units: i64,
    pub put_back: i64,
}

impl StockUse {
    /// Those of `report`, what used the most first.
    pub async fn of(report: &StockReport) -> laravel::Result<Vec<Self>> {
        let used = report.used();
        let items = CatalogueItem::query()
            .filter(CatalogueItem::id.is_in(used.keys().copied()))
            .order_by(CatalogueItem::name);
        let one = |item: CatalogueItem| {
            let of_item = used.get(&item.id)?;
            Some(Self {
                item_id: item.id,
                name: item.name,
                kind: item.kind,
                icon: item.icon,
                colour: item.colour,
                units: of_item.units,
                put_back: of_item.put_back,
            })
        };
        let mut rows: Vec<Self> = items.get().await?.into_iter().filter_map(one).collect();
        rows.sort_by_key(|row| -row.units);
        Ok(rows)
    }
}
