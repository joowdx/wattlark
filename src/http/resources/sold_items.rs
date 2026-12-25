//! What an order was bought with, on the queue of the web and of the app (018 FR-029, 021 FR-031).

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::ServicePhotoResource;
use super::service_photos::PhotosBySold;
use crate::models::{CatalogueItem, ItemKind, NoPhoto, Sale, SoldItem};
use crate::services::order_states::OrderState;

/// One item, by the name it was sold under. Run n of a kind is the nth of that kind in the list.
#[derive(Debug, Serialize)]
pub struct SoldItemResource<P> {
    pub kind: ItemKind,
    pub name: String,
    pub quantity: i64,
    /// The name of the package it was in.
    pub package: Option<String>,
    /// The queue follows it although it needs no machine (021).
    pub tracked: bool,
    /// The item's picture as it is now; None for a washer or dryer item.
    pub icon: Option<String>,
    pub colour: Option<i64>,
    /// In the order taken.
    pub photos: Vec<P>,
    /// Why it has none although one was required.
    pub no_photo: Option<NoPhoto>,
}

/// The pictures and photos of what some orders were bought with, read with a fixed number of
/// queries.
pub(super) struct Bought {
    pictures: HashMap<Uuid, (String, i64)>,
    photos: PhotosBySold,
}

impl Bought {
    pub(super) async fn of(orders: &[OrderState]) -> laravel::Result<Self> {
        let items = orders.iter().flat_map(|o| &o.bought).map(|i| i.item_id);
        let sales: Vec<Sale> = orders.iter().map(|o| o.sale.clone()).collect();
        Ok(Self {
            pictures: CatalogueItem::pictures(items).await?,
            photos: PhotosBySold::of(&sales).await?,
        })
    }

    /// What `order` was bought with. Its photos are given once.
    pub(super) fn take<P: From<ServicePhotoResource>>(
        &mut self,
        order: &OrderState,
    ) -> Vec<SoldItemResource<P>> {
        let item = |sold: &SoldItem| {
            let (icon, colour) = self.pictures.get(&sold.item_id).cloned().unzip();
            let photos = self.photos.take(sold.part_id.unwrap_or(sold.line_id));
            SoldItemResource {
                kind: sold.kind,
                name: sold.name.clone(),
                quantity: sold.quantity,
                package: sold.package.clone(),
                tracked: sold.tracked,
                icon,
                colour,
                photos: photos.into_iter().map(Into::into).collect(),
                no_photo: sold.no_photo,
            }
        };
        order.bought.iter().map(item).collect()
    }
}
