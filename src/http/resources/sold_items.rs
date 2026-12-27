//! What an order was bought with, on the queue of the web and of the app (018 FR-029, 021 FR-022).

use std::collections::{HashMap, HashSet};

use laravel::str::Uuid;
use serde::Serialize;

use super::families::NamedValues;
use super::photo_changes::WaitingChanges;
use super::service_photos::{PhotosBySold, why_none};
use super::sold_add_ons::{AppSoldAddOn, SoldAddOnResource};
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
    pub item_id: Uuid,
    pub kind: ItemKind,
    pub name: String,
    /// Which one it was, of an item with variants (025).
    pub variant: Option<NamedValues>,
    /// The item's picture as it is now; None for a washer or dryer item.
    pub icon: Option<String>,
    pub colour: Option<i64>,
    pub quantity: i64,
    pub package: Option<SoldPackageResource>,
    /// The queue follows it although it needs no machine (021).
    pub tracked: bool,
    pub queue_id: Option<Uuid>,
    /// As it was when it was sold.
    pub asks_photo: Asks,
    /// Its single items whose photos can still be changed.
    pub open_pieces: Vec<i64>,
    /// In the order taken.
    pub photos: Vec<ServicePhotoResource>,
    /// Why it has none although one was required.
    pub no_photo: Option<NoPhoto>,
    /// What was taken with its single items, by single item (024). With the first item of a package: what
    /// was taken with one package.
    pub add_ons: Vec<SoldAddOnResource>,
}

/// The package that an item was in.
#[derive(Debug, Serialize)]
pub struct SoldPackageResource {
    /// Tells two lines of one package apart.
    pub line_no: i64,
    pub item_id: Uuid,
    pub name: String,
    pub icon: Option<String>,
    pub colour: Option<i64>,
    pub quantity: i64,
    /// Those that an add-on of the package itself asked for, with the first item in it (024).
    pub photos: Vec<ServicePhotoResource>,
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
    /// Which one it was, of an item with variants (025).
    pub variant: Option<NamedValues>,
    pub quantity: i64,
    /// The name of the package it was in.
    pub package: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub package_line: Option<AppPackageLine>,
    pub tracked: bool,
    pub queue_id: Option<Uuid>,
    /// As it was when it was sold.
    pub asks_photo: Asks,
    pub photos: Vec<AppPhoto>,
    pub no_photo: Option<NoPhoto>,
    /// A change of one of its photos waits for the owner.
    pub change_waiting: bool,
    /// As in [`SoldItemResource`].
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub add_ons: Vec<AppSoldAddOn>,
}

/// The line of the sale that a package was.
#[derive(Debug, Serialize)]
pub struct AppPackageLine {
    pub line_no: i64,
    pub item_id: Uuid,
    pub quantity: i64,
    /// As in [`SoldPackageResource`].
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub photos: Vec<AppPhoto>,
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

    /// Those of the package itself that `sold` was in, given with the first item in it.
    fn take_of_package(&mut self, sold: &SoldItem) -> Vec<ServicePhotoResource> {
        match sold.part_id {
            Some(_) => self.0.take(sold.line_id),
            None => Vec::new(),
        }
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

    pub(super) fn get(&self, item: Uuid) -> (Option<String>, Option<i64>) {
        self.0.get(&item).cloned().unzip()
    }
}

fn open_pieces(order: &OrderState, sold: &SoldItem) -> Vec<i64> {
    if order.voided_ms.is_some() {
        return Vec::new();
    }
    let is_open = |piece: &i64| {
        sold.photo_asked(&order.bought, *piece) != Asks::No
            && order.now.takes_photos_of(sold, *piece)
    };
    (1..=sold.quantity).filter(is_open).collect()
}

impl SoldItemResource {
    pub(super) fn list(
        order: &OrderState,
        pictures: &Pictures,
        photos: &mut BoughtPhotos,
    ) -> Vec<Self> {
        let sold = SoldItem::with_add_ons(&order.bought).into_iter();
        let sold = sold.map(|(sold, add_ons)| {
            let (icon, colour) = pictures.get(sold.item_id);
            let of_package = photos.take_of_package(sold);
            let package = sold.package.as_ref().map(|package| {
                let (icon, colour) = pictures.get(package.item_id);
                SoldPackageResource {
                    line_no: sold.line_no,
                    item_id: package.item_id,
                    name: package.name.clone(),
                    icon,
                    colour,
                    quantity: package.quantity,
                    photos: of_package.clone(),
                }
            });
            let own = photos.take(sold);
            let shown = if package.is_some() { &of_package } else { &own };
            let add_ons = add_ons.into_iter();
            let add_ons = add_ons.filter_map(|a| SoldAddOnResource::new(a, pictures, shown));
            let add_ons = add_ons.collect();
            Self {
                line: sold.line_no,
                part: sold.part_no,
                item_id: sold.item_id,
                kind: sold.kind,
                name: sold.name.clone(),
                variant: sold.variant.clone().map(Into::into),
                icon,
                colour,
                quantity: sold.quantity,
                package,
                tracked: sold.tracked,
                queue_id: sold.queue_id,
                asks_photo: sold.asks_photo,
                open_pieces: open_pieces(order, sold),
                no_photo: why_none(sold.no_photo, &own, sold.quantity),
                photos: own,
                add_ons,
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
        let sold = SoldItem::with_add_ons(&order.bought).into_iter();
        let sold = sold.map(|(sold, add_ons)| {
            let of_package = photos.take_of_package(sold);
            let own = photos.take(sold);
            let in_package = sold.package.is_some();
            let shown = if in_package { &of_package } else { &own };
            let add_ons = add_ons.into_iter();
            let add_ons = add_ons.filter_map(|a| AppSoldAddOn::new(a, order.sale.id, shown));
            let add_ons = add_ons.collect();
            Self {
                line: sold.line_no,
                part: sold.part_no,
                item_id: sold.item_id,
                kind: sold.kind,
                name: sold.name.clone(),
                variant: sold.variant.clone().map(Into::into),
                quantity: sold.quantity,
                package: sold.package.as_ref().map(|p| p.name.clone()),
                package_line: sold.package.as_ref().map(|p| AppPackageLine {
                    line_no: sold.line_no,
                    item_id: p.item_id,
                    quantity: p.quantity,
                    photos: of_package.into_iter().map(Into::into).collect(),
                }),
                tracked: sold.tracked,
                queue_id: sold.queue_id,
                asks_photo: sold.asks_photo,
                no_photo: why_none(sold.no_photo, &own, sold.quantity),
                photos: own.into_iter().map(Into::into).collect(),
                change_waiting: waiting.of_item(order.order.id, sold),
                add_ons,
            }
        });
        sold.collect()
    }
}
