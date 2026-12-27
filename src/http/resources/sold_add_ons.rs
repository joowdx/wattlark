//! What was taken with the items of an order, on the queue of the web and of the app (024).

use laravel::str::Uuid;
use serde::Serialize;

use super::ServicePhotoResource;
use super::families::NamedValues;
use super::sold_items::Pictures;
use crate::models::{Asks, ItemKind, NoPhoto, SoldItem};

/// What was taken with one single item, by the name it was sold under.
#[derive(Debug, Serialize)]
pub struct SoldAddOnResource {
    /// The single item, from 1.
    pub piece: i64,
    pub item_id: Uuid,
    pub item_name: String,
    pub variant: Option<NamedValues>,
    pub item_kind: ItemKind,
    pub icon: Option<String>,
    pub colour: Option<i64>,
    pub quantity: i64,
    pub tracked: bool,
    pub queue_id: Option<Uuid>,
    pub asks_photo: Asks,
    /// Why there is no photo although this required one and the item itself did not.
    pub no_photo: Option<NoPhoto>,
}

/// A [`SoldAddOnResource`] for the app, which has its picture from the price list.
#[derive(Debug, Serialize)]
pub struct AppSoldAddOn {
    /// The sale that added it later; none for one sold with the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sale_id: Option<Uuid>,
    pub piece: i64,
    pub item_id: Uuid,
    pub item_name: String,
    pub variant: Option<NamedValues>,
    pub item_kind: ItemKind,
    pub quantity: i64,
    pub tracked: bool,
    pub queue_id: Option<Uuid>,
    pub asks_photo: Asks,
    pub no_photo: Option<NoPhoto>,
}

impl SoldAddOnResource {
    pub(super) fn new(
        sold: &SoldItem,
        pictures: &Pictures,
        photos: &[ServicePhotoResource],
    ) -> Option<Self> {
        let piece = sold.taken_with.as_ref()?.piece;
        let (icon, colour) = pictures.get(sold.item_id);
        Some(Self {
            piece,
            item_id: sold.item_id,
            item_name: sold.name.clone(),
            variant: sold.variant.clone().map(Into::into),
            item_kind: sold.kind,
            icon,
            colour,
            quantity: sold.quantity,
            tracked: sold.tracked,
            queue_id: sold.queue_id,
            asks_photo: sold.asks_photo,
            no_photo: still_none(sold, piece, photos),
        })
    }
}

impl AppSoldAddOn {
    /// `first` is the sale that made the order.
    pub(super) fn new(
        sold: &SoldItem,
        first: Uuid,
        photos: &[ServicePhotoResource],
    ) -> Option<Self> {
        let piece = sold.taken_with.as_ref()?.piece;
        Some(Self {
            sale_id: (sold.sale_id != first).then_some(sold.sale_id),
            piece,
            item_id: sold.item_id,
            item_name: sold.name.clone(),
            variant: sold.variant.clone().map(Into::into),
            item_kind: sold.kind,
            quantity: sold.quantity,
            tracked: sold.tracked,
            queue_id: sold.queue_id,
            asks_photo: sold.asks_photo,
            no_photo: still_none(sold, piece, photos),
        })
    }
}

/// Why the single item of an add-on has no photo, while it has none.
fn still_none(add_on: &SoldItem, piece: i64, photos: &[ServicePhotoResource]) -> Option<NoPhoto> {
    let has = photos.iter().any(|photo| photo.piece == piece);
    add_on.no_photo.filter(|_| !has)
}
