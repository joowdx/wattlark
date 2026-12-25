//! What a sale sold, line by line, with what was in each package (018), for the web and the app.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::service_photos::PhotosBySold;
use super::{AppPhoto, MoneyResource, ServicePhotoResource};
use crate::models::{CatalogueItem, ItemKind, NoPhoto, Sale, SaleLine, SaleLinePart};
use crate::support::Money;

#[derive(Clone, Debug, Serialize)]
pub struct SaleLineResource {
    pub item_id: Uuid,
    pub item_name: String,
    pub item_kind: ItemKind,
    /// The item's picture as it is now; None for a washer or dryer item.
    pub icon: Option<String>,
    pub colour: Option<i64>,
    pub quantity: i64,
    pub unit_price: MoneyResource,
    pub line_total: MoneyResource,
    /// Whether it was a service that the queue follows (021).
    pub tracked: bool,
    /// Why it has no photo although one was required (021).
    pub no_photo: Option<NoPhoto>,
    pub photos: Vec<ServicePhotoResource>,
    /// What was in one package; empty for any other item.
    pub parts: Vec<SalePartResource>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SalePartResource {
    pub item_id: Uuid,
    pub item_name: String,
    pub item_kind: ItemKind,
    /// In one package.
    pub quantity: i64,
    /// The name of the choice it was picked in.
    pub choice: Option<String>,
    pub tracked: bool,
    pub no_photo: Option<NoPhoto>,
    pub photos: Vec<ServicePhotoResource>,
}

/// A [`SalePartResource`] for the app.
#[derive(Debug, Serialize)]
pub struct AppSalePart {
    pub item_id: Uuid,
    pub item_name: String,
    pub item_kind: ItemKind,
    pub quantity: i64,
    pub choice: Option<String>,
    pub tracked: bool,
    pub no_photo: Option<NoPhoto>,
    pub photos: Vec<AppPhoto>,
}

#[derive(Debug, Serialize)]
pub struct AppSaleLine {
    pub item_id: Uuid,
    pub item_name: String,
    pub item_kind: ItemKind,
    pub quantity: i64,
    pub unit_price_minor: i64,
    pub line_total_minor: i64,
    pub tracked: bool,
    pub no_photo: Option<NoPhoto>,
    pub photos: Vec<AppPhoto>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<AppSalePart>,
}

impl SaleLineResource {
    /// The lines of each of `sales`, in their order.
    pub(super) async fn of_sales(
        sales: &[Sale],
        currency: &str,
    ) -> laravel::Result<HashMap<Uuid, Vec<Self>>> {
        let lines = SaleLine::query()
            .filter(SaleLine::sale_id.is_in(sales.iter().map(|s| s.id)))
            .order_by(SaleLine::line_no)
            .get()
            .await?;
        let mut parts = SaleLinePart::by_line(SaleLinePart::of(&lines).await?);
        let mut photos = PhotosBySold::of(sales).await?;
        let pictures = CatalogueItem::pictures(lines.iter().map(|l| l.item_id)).await?;
        let money = |minor: i64| MoneyResource::new(Money(minor), currency);
        let mut of_sale: HashMap<Uuid, Vec<Self>> = HashMap::new();
        for line in lines {
            let (icon, colour) = pictures.get(&line.item_id).cloned().unzip();
            let parts = parts.remove(&line.id).unwrap_or_default().into_iter();
            let parts = parts.map(|part| {
                let photos = photos.take(part.id);
                SalePartResource::new(part, photos)
            });
            let parts = parts.collect();
            of_sale.entry(line.sale_id).or_default().push(Self {
                item_id: line.item_id,
                icon,
                colour,
                item_name: line.item_name,
                item_kind: line.item_kind,
                quantity: line.quantity,
                unit_price: money(line.unit_price_minor),
                line_total: money(line.line_total_minor),
                tracked: line.tracked,
                no_photo: line.no_photo,
                photos: photos.take(line.id),
                parts,
            });
        }
        Ok(of_sale)
    }
}

impl SalePartResource {
    fn new(part: SaleLinePart, photos: Vec<ServicePhotoResource>) -> Self {
        Self {
            item_id: part.item_id,
            item_name: part.item_name,
            item_kind: part.item_kind,
            quantity: part.quantity,
            choice: part.choice_name,
            tracked: part.tracked,
            no_photo: part.no_photo,
            photos,
        }
    }
}

impl From<SalePartResource> for AppSalePart {
    fn from(part: SalePartResource) -> Self {
        Self {
            item_id: part.item_id,
            item_name: part.item_name,
            item_kind: part.item_kind,
            quantity: part.quantity,
            choice: part.choice,
            tracked: part.tracked,
            no_photo: part.no_photo,
            photos: part.photos.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<SaleLineResource> for AppSaleLine {
    fn from(line: SaleLineResource) -> Self {
        Self {
            item_id: line.item_id,
            item_name: line.item_name,
            item_kind: line.item_kind,
            quantity: line.quantity,
            unit_price_minor: line.unit_price.minor,
            line_total_minor: line.line_total.minor,
            tracked: line.tracked,
            no_photo: line.no_photo,
            photos: line.photos.into_iter().map(Into::into).collect(),
            parts: line.parts.into_iter().map(Into::into).collect(),
        }
    }
}

impl AppSaleLine {
    /// The products that left the stock with this line, alone or in a package.
    pub fn products(&self) -> impl Iterator<Item = Uuid> {
        let alone = (self.item_kind, self.item_id);
        let parts = self.parts.iter().map(|p| (p.item_kind, p.item_id));
        let sold = parts.chain([alone]).filter(|(kind, _)| kind.stocked());
        sold.map(|(_, item)| item)
    }
}
