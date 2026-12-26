//! What an order was bought with, on the queue of the web and of the app (018 FR-029, 021 FR-022).

use std::collections::{HashMap, HashSet};

use laravel::str::Uuid;
use serde::Serialize;

use super::photo_changes::WaitingChanges;
use super::service_photos::{PhotosBySold, why_none};
use super::{AppPhoto, ServicePhotoResource};
use crate::models::{Asks, CatalogueItem, ItemKind, NoPhoto, Sale, SoldItem};
use crate::services::order_states::OrderState;

/// One item, by the name it was sold under. Run n of a kind is the nth of that kind in the list.
#[derive(Debug, Serialize)]
pub struct SoldItemResource {
    /// Its place in the sale, from 1.
    pub line: i64,
    /// Its place in the package of that line; None outside one.
    pub part: Option<i64>,
    pub kind: ItemKind,
    pub name: String,
    /// The item's picture as it is now; None for a washer or dryer item.
    pub icon: Option<String>,
    pub colour: Option<i64>,
    pub quantity: i64,
    pub package: Option<SoldPackageResource>,
    /// The queue follows it although it needs no machine (021).
    pub tracked: bool,
    /// As it was when it was sold.
    pub asks_photo: Asks,
    /// Whether its photos can still be changed.
    pub photos_open: bool,
    /// In the order taken.
    pub photos: Vec<ServicePhotoResource>,
    /// Why it has none although one was required.
    pub no_photo: Option<NoPhoto>,
}

/// The package that an item was in.
#[derive(Debug, Serialize)]
pub struct SoldPackageResource {
    /// Tells two lines of one package apart.
    pub line_no: i64,
    pub name: String,
    pub icon: Option<String>,
    pub colour: Option<i64>,
    pub quantity: i64,
}

/// The app has its pictures from the price list.
#[derive(Debug, Serialize)]
pub struct AppSoldItem {
    /// Its place in the sale, from 1.
    pub line: i64,
    /// Its place in the package of that line; None outside one.
    pub part: Option<i64>,
    pub item_id: Uuid,
    pub kind: ItemKind,
    pub name: String,
    pub quantity: i64,
    /// The name of the package it was in.
    pub package: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub package_line: Option<AppPackageLine>,
    pub tracked: bool,
    /// As it was when it was sold.
    pub asks_photo: Asks,
    pub photos: Vec<AppPhoto>,
    pub no_photo: Option<NoPhoto>,
    /// A change of one of its photos waits for the owner.
    pub change_waiting: bool,
}

/// The line of the sale that a package was.
#[derive(Debug, Serialize)]
pub struct AppPackageLine {
    pub line_no: i64,
    pub item_id: Uuid,
    pub quantity: i64,
}

/// The photos of what some orders were bought with, read with a fixed number of queries. Those of
/// an order are given once.
pub(super) struct BoughtPhotos(PhotosBySold);

impl BoughtPhotos {
    pub(super) async fn of(orders: &[OrderState]) -> laravel::Result<Self> {
        let sales: Vec<Sale> = orders.iter().map(|o| o.sale.clone()).collect();
        Ok(Self(PhotosBySold::of(&sales).await?))
    }

    fn take(&mut self, sold: &SoldItem) -> Vec<ServicePhotoResource> {
        self.0.take(sold.part_id.unwrap_or(sold.line_id))
    }
}

/// The pictures of what some orders were bought with, as they are now.
pub(super) struct Pictures(HashMap<Uuid, (String, i64)>);

impl Pictures {
    pub(super) async fn of(orders: &[OrderState]) -> laravel::Result<Self> {
        let bought = orders.iter().flat_map(|o| &o.bought);
        let items: HashSet<Uuid> = bought.flat_map(SoldItem::item_ids).collect();
        Ok(Self(CatalogueItem::pictures(items).await?))
    }

    fn get(&self, item: Uuid) -> (Option<String>, Option<i64>) {
        self.0.get(&item).cloned().unzip()
    }
}

impl SoldItemResource {
    pub(super) fn list(
        order: &OrderState,
        pictures: &Pictures,
        photos: &mut BoughtPhotos,
    ) -> Vec<Self> {
        let sold = order.bought.iter().map(|sold| {
            let (icon, colour) = pictures.get(sold.item_id);
            let package = sold.package.as_ref().map(|package| {
                let (icon, colour) = pictures.get(package.item_id);
                SoldPackageResource {
                    line_no: sold.line_no,
                    name: package.name.clone(),
                    icon,
                    colour,
                    quantity: package.quantity,
                }
            });
            let asks = sold.asks_photo != Asks::No;
            let photos = photos.take(sold);
            Self {
                line: sold.line_no,
                part: sold.part_no,
                kind: sold.kind,
                name: sold.name.clone(),
                icon,
                colour,
                quantity: sold.quantity,
                package,
                tracked: sold.tracked,
                asks_photo: sold.asks_photo,
                photos_open: asks && order.voided_ms.is_none() && order.now.takes_photos_of(sold),
                no_photo: why_none(sold.no_photo, &photos, sold.quantity),
                photos,
            }
        });
        sold.collect()
    }
}

impl AppSoldItem {
    pub(super) fn list(
        order: &OrderState,
        photos: &mut BoughtPhotos,
        waiting: &WaitingChanges,
    ) -> Vec<Self> {
        let sold = order.bought.iter().map(|sold| {
            let photos = photos.take(sold);
            Self {
                line: sold.line_no,
                part: sold.part_no,
                item_id: sold.item_id,
                kind: sold.kind,
                name: sold.name.clone(),
                quantity: sold.quantity,
                package: sold.package.as_ref().map(|p| p.name.clone()),
                package_line: sold.package.as_ref().map(|p| AppPackageLine {
                    line_no: sold.line_no,
                    item_id: p.item_id,
                    quantity: p.quantity,
                }),
                tracked: sold.tracked,
                asks_photo: sold.asks_photo,
                no_photo: why_none(sold.no_photo, &photos, sold.quantity),
                photos: photos.into_iter().map(Into::into).collect(),
                change_waiting: waiting.of_item(order.order.id, sold),
            }
        });
        sold.collect()
    }
}
