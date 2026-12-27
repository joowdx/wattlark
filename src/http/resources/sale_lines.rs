//! What a sale sold, line by line, with what was in each package (018), for the web and the app.

use std::collections::{HashMap, HashSet};

use laravel::str::Uuid;
use serde::Serialize;

use super::families::NamedValues;
use super::service_photos::{PhotosBySold, why_none};
use super::{AppPhoto, MoneyResource, ServicePhotoResource};
use crate::models::{
    Asks, CatalogueItem, ItemKind, NoPhoto, Sale, SaleAddOn, SaleLine, SaleLinePart,
};
use crate::support::Money;

#[derive(Clone, Debug, Serialize)]
pub struct SaleLineResource {
    pub item_id: Uuid,
    pub item_name: String,
    /// Which one it was, of an item with variants (025).
    pub variant: Option<NamedValues>,
    pub item_kind: ItemKind,
    /// The item's picture as it is now; None for a washer or dryer item.
    pub icon: Option<String>,
    pub colour: Option<i64>,
    pub quantity: i64,
    pub unit_price: MoneyResource,
    pub line_total: MoneyResource,
    /// Whether it was a service that the queue follows (021).
    pub tracked: bool,
    /// As it was when it was sold (021).
    pub asks_photo: Asks,
    /// Why it has no photo although one was required (021).
    pub no_photo: Option<NoPhoto>,
    pub photos: Vec<ServicePhotoResource>,
    /// What was in one package; empty for any other item.
    pub parts: Vec<SalePartResource>,
    /// What was taken with its single items, by single item (024). Those of a package are taken with one
    /// package.
    pub add_ons: Vec<SaleAddOnResource>,
}

/// What was taken with one single item of a line, as it was sold.
#[derive(Clone, Debug, Serialize)]
pub struct SaleAddOnResource {
    /// The single item, from 1.
    pub piece: i64,
    pub item_id: Uuid,
    pub item_name: String,
    pub variant: Option<NamedValues>,
    pub item_kind: ItemKind,
    pub icon: Option<String>,
    pub colour: Option<i64>,
    pub quantity: i64,
    pub unit_price: MoneyResource,
    pub total: MoneyResource,
    /// Why there is no photo although this required one and the item itself did not.
    pub no_photo: Option<NoPhoto>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SalePartResource {
    pub item_id: Uuid,
    pub item_name: String,
    pub variant: Option<NamedValues>,
    pub item_kind: ItemKind,
    /// The item's picture as it is now; None for a washer or dryer item.
    pub icon: Option<String>,
    pub colour: Option<i64>,
    /// In one package.
    pub quantity: i64,
    /// The item's own price when it was sold.
    pub unit_price: MoneyResource,
    /// The name of the choice it was picked in.
    pub choice: Option<String>,
    pub tracked: bool,
    pub asks_photo: Asks,
    pub no_photo: Option<NoPhoto>,
    pub photos: Vec<ServicePhotoResource>,
}

/// A [`SalePartResource`] for the app.
#[derive(Debug, Serialize)]
pub struct AppSalePart {
    pub item_id: Uuid,
    pub item_name: String,
    pub variant: Option<NamedValues>,
    pub item_kind: ItemKind,
    pub quantity: i64,
    pub unit_price_minor: i64,
    pub choice: Option<String>,
    pub tracked: bool,
    pub asks_photo: Asks,
    pub no_photo: Option<NoPhoto>,
    pub photos: Vec<AppPhoto>,
}

#[derive(Debug, Serialize)]
pub struct AppSaleLine {
    pub item_id: Uuid,
    pub item_name: String,
    pub variant: Option<NamedValues>,
    pub item_kind: ItemKind,
    pub quantity: i64,
    pub unit_price_minor: i64,
    pub line_total_minor: i64,
    pub tracked: bool,
    pub asks_photo: Asks,
    pub no_photo: Option<NoPhoto>,
    pub photos: Vec<AppPhoto>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<AppSalePart>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub add_ons: Vec<AppSaleAddOn>,
}

/// A [`SaleAddOnResource`] for the app.
#[derive(Debug, Serialize)]
pub struct AppSaleAddOn {
    pub piece: i64,
    pub item_id: Uuid,
    pub item_name: String,
    pub variant: Option<NamedValues>,
    pub item_kind: ItemKind,
    pub quantity: i64,
    pub unit_price_minor: i64,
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
        let mut photos = PhotosBySold::of(sales).await?;
        let parts = SaleLinePart::of(&lines).await?;
        let sold = lines.iter().map(|l| l.item_id);
        let sold = sold.chain(parts.iter().map(|p| p.item_id));
        let mut add_ons = SaleAddOn::of(sales.iter().map(|s| s.id)).await?;
        // What another of `sales` added to an order later is in that sale's own list.
        let own: HashSet<_> = lines.iter().map(|l| (l.id, l.sale_id)).collect();
        add_ons.retain(|a| own.contains(&(a.sale_line_id, a.sale_id)));
        let sold = sold.chain(add_ons.iter().map(|a| a.item_id));
        let pictures = CatalogueItem::pictures(sold).await?;
        let picture = |item: Uuid| pictures.get(&item).cloned().unzip();
        let money = |minor: i64| MoneyResource::new(Money(minor), currency);
        let part = |part: SaleLinePart, sold: i64, photos: Vec<ServicePhotoResource>| {
            let (icon, colour) = picture(part.item_id);
            SalePartResource {
                item_id: part.item_id,
                item_name: part.item_name,
                variant: NamedValues::read(part.variant.as_deref()),
                item_kind: part.item_kind,
                icon,
                colour,
                quantity: part.quantity,
                unit_price: money(part.unit_price_minor),
                choice: part.choice_name,
                tracked: part.tracked,
                asks_photo: part.asks_photo,
                no_photo: why_none(part.no_photo, &photos, sold * part.quantity),
                photos,
            }
        };
        let add_on = |add_on: SaleAddOn, photos: &[ServicePhotoResource]| {
            let (icon, colour) = picture(add_on.item_id);
            let has_photo = photos.iter().any(|photo| photo.piece == add_on.piece);
            SaleAddOnResource {
                total: money(add_on.total_minor()),
                piece: add_on.piece,
                item_id: add_on.item_id,
                item_name: add_on.item_name,
                variant: NamedValues::read(add_on.variant.as_deref()),
                item_kind: add_on.item_kind,
                icon,
                colour,
                quantity: add_on.quantity,
                unit_price: money(add_on.unit_price_minor),
                no_photo: add_on.no_photo.filter(|_| !has_photo),
            }
        };
        let mut parts = SaleLinePart::by_line(parts);
        let mut add_ons = SaleAddOn::by_line(add_ons);
        let mut of_sale: HashMap<Uuid, Vec<Self>> = HashMap::new();
        for line in lines {
            let (icon, colour) = picture(line.item_id);
            let parts = parts.remove(&line.id).unwrap_or_default().into_iter();
            let parts = parts.map(|p| (photos.take(p.id), p));
            let parts = parts.map(|(photos, p)| part(p, line.quantity, photos));
            let parts = parts.collect();
            let photos = photos.take(line.id);
            let add_ons = add_ons.remove(&line.id).unwrap_or_default().into_iter();
            let add_ons = add_ons.map(|a| add_on(a, &photos)).collect();
            of_sale.entry(line.sale_id).or_default().push(Self {
                item_id: line.item_id,
                icon,
                colour,
                item_name: line.item_name,
                variant: NamedValues::read(line.variant.as_deref()),
                item_kind: line.item_kind,
                quantity: line.quantity,
                unit_price: money(line.unit_price_minor),
                line_total: money(line.line_total_minor),
                tracked: line.tracked,
                asks_photo: line.asks_photo,
                no_photo: why_none(line.no_photo, &photos, line.quantity),
                photos,
                parts,
                add_ons,
            });
        }
        Ok(of_sale)
    }
}

impl From<SalePartResource> for AppSalePart {
    fn from(part: SalePartResource) -> Self {
        Self {
            item_id: part.item_id,
            item_name: part.item_name,
            variant: part.variant,
            item_kind: part.item_kind,
            quantity: part.quantity,
            unit_price_minor: part.unit_price.minor,
            choice: part.choice,
            tracked: part.tracked,
            asks_photo: part.asks_photo,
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
            variant: line.variant,
            item_kind: line.item_kind,
            quantity: line.quantity,
            unit_price_minor: line.unit_price.minor,
            line_total_minor: line.line_total.minor,
            tracked: line.tracked,
            asks_photo: line.asks_photo,
            no_photo: line.no_photo,
            photos: line.photos.into_iter().map(Into::into).collect(),
            parts: line.parts.into_iter().map(Into::into).collect(),
            add_ons: line.add_ons.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<SaleAddOnResource> for AppSaleAddOn {
    fn from(add_on: SaleAddOnResource) -> Self {
        Self {
            piece: add_on.piece,
            item_id: add_on.item_id,
            item_name: add_on.item_name,
            variant: add_on.variant,
            item_kind: add_on.item_kind,
            quantity: add_on.quantity,
            unit_price_minor: add_on.unit_price.minor,
        }
    }
}

impl AppSaleLine {
    /// The products that left the stock with this line: alone, in a package or as an add-on.
    pub fn products(&self) -> impl Iterator<Item = Uuid> {
        let alone = (self.item_kind, self.item_id);
        let parts = self.parts.iter().map(|p| (p.item_kind, p.item_id));
        let add_ons = self.add_ons.iter().map(|a| (a.item_kind, a.item_id));
        let sold = parts
            .chain(add_ons)
            .chain([alone])
            .filter(|(kind, _)| kind.stocked());
        sold.map(|(_, item)| item)
    }
}
