//! A held sale as the owner reads it: what the tablet sold, and the price or the parts that its item
//! never had.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::held_contents::{HeldContent, Read, SaleRef, items, name};
use super::held_records::money;
use super::{MoneyResource, SalePaymentResource};
use crate::actions::sale_asks::{Lack, Sold, lacking};
use crate::actions::sale_photos::Taken;
use crate::actions::sales::{NewLine, NewSale};
use crate::actions::{sale_packages, sale_payments};
use crate::models::{
    AskedFor, CatalogueItem, HeldName, HeldReason, NoPhoto, PhoneRecord, Sale, SaleName, Shop,
};

#[derive(Debug, Serialize)]
pub struct HeldSaleLine {
    pub name: String,
    pub quantity: i64,
    pub unit_price: MoneyResource,
    #[serde(flatten)]
    pub taken: HeldPhotos,
    /// What was in one package; empty for any other item.
    pub parts: Vec<HeldSalePart>,
}

#[derive(Debug, Serialize)]
pub struct HeldSalePart {
    pub item_id: Uuid,
    pub item_name: String,
    /// In one package.
    pub quantity: i64,
    #[serde(flatten)]
    pub taken: HeldPhotos,
}

/// What a line or a part has of the photos it asked for (021); the tablet sends them after the
/// decision.
#[derive(Debug, Serialize)]
pub struct HeldPhotos {
    pub photos: usize,
    pub no_photo: Option<NoPhoto>,
    /// One was required, and nothing says why there is none.
    pub photo_missing: bool,
}

impl From<Sold> for HeldPhotos {
    fn from(sold: Sold) -> Self {
        Self {
            photos: sold.photos,
            no_photo: sold.no_photo,
            photo_missing: sold.lacks_photo().is_some(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct WrongPrice {
    pub item: String,
    pub price: MoneyResource,
}

/// A package that never had the parts it was sold with (018).
#[derive(Debug, Serialize)]
pub struct WrongParts {
    pub item: String,
}

pub(super) async fn read(
    shop: &Shop,
    record: &PhoneRecord,
    sale: NewSale,
) -> laravel::Result<Read> {
    let parts = sale.lines.iter().flat_map(|l| &l.parts).map(|p| p.item_id);
    let sold = sale.lines.iter().map(|l| l.item_id).chain(parts);
    let items = items(shop, sold.collect()).await?;
    let order_number = sale.order_number;
    let mut wrong_price = None;
    if record.held_reason == Some(HeldReason::UnknownPrice) {
        for line in &sale.lines {
            let Some(item) = items.get(&line.item_id) else {
                continue;
            };
            if !item.had_price(line.shown_minor, record.made_ms).await? {
                wrong_price = Some(WrongPrice {
                    item: item.name.clone(),
                    price: money(line.shown_minor, shop),
                });
                break;
            }
        }
    }
    let wrong_parts = match record.held_reason {
        Some(HeldReason::UnknownParts) => wrong_parts(&items, &sale, record.made_ms).await?,
        _ => None,
    };
    let total = sale.lines.iter().fold(0_i64, |sum, l| {
        sum.saturating_add(l.shown_minor.saturating_mul(l.quantity))
    });
    let stored = Sale::recorded_on(record.phone_id, &record.record_key).await?;
    let known = SalePaymentResource::many(stored.as_slice(), &shop.currency).await?;
    let payment = match known.into_values().next() {
        Some(payment) => payment,
        None => SalePaymentResource::held(shop, record, sale.payment, total).await?,
    };
    let clash = match &payment.reference {
        Some(number) if record.held_reason == Some(HeldReason::ReferenceUsed) => {
            sale_payments::live_with_reference(shop.id, number.trim()).await?
        }
        _ => None,
    };
    let name_on_bag = name_on_bag(record, stored.as_ref()).await?;
    let asking: Vec<Sold> = sale.lines.iter().flat_map(asking).collect();
    let name_missing = lacking(&asking, name_on_bag.as_deref()).contains(&Lack::Name);
    let lines = sale.lines.into_iter().map(|l| HeldSaleLine {
        name: name(&items, l.item_id),
        quantity: l.quantity,
        unit_price: money(l.shown_minor, shop),
        taken: held(l.asked, l.quantity, &l.taken).into(),
        parts: l
            .parts
            .iter()
            .map(|p| HeldSalePart {
                item_id: p.item_id,
                item_name: name(&items, p.item_id),
                quantity: p.quantity,
                taken: held(p.asked, l.quantity * p.quantity, &p.taken).into(),
            })
            .collect(),
    });
    Ok(Read {
        content: Some(HeldContent::Sale {
            payment,
            name: name_on_bag,
            name_missing,
            sale_id: stored.map(|s| s.id),
            order_number,
            total: money(total, shop),
            lines: lines.collect(),
        }),
        clash: clash.map(|s| SaleRef::new(&s, shop)).transpose()?,
        wrong_price,
        wrong_parts,
    })
}

/// What `line` and its parts were asked for, and what they got.
fn asking(line: &NewLine) -> impl Iterator<Item = Sold> {
    let parts = line.parts.iter();
    let parts = parts.map(|p| held(p.asked, line.quantity * p.quantity, &p.taken));
    parts.chain([held(line.asked, line.quantity, &line.taken)])
}

fn held(asked: Option<AskedFor>, pieces: i64, taken: &Taken) -> Sold {
    Sold::new(asked.unwrap_or(AskedFor::NOTHING), pieces, taken)
}

/// The first package of `sale` that never had its parts before `ms`.
async fn wrong_parts(
    items: &HashMap<Uuid, CatalogueItem>,
    sale: &NewSale,
    ms: i64,
) -> laravel::Result<Option<WrongParts>> {
    for line in sale.lines.iter().filter(|l| !l.parts.is_empty()) {
        if let Some(package) = items.get(&line.item_id)
            && sale_packages::set_before(package.id, &line.parts, ms)
                .await?
                .is_none()
        {
            let item = package.name.clone();
            return Ok(Some(WrongParts { item }));
        }
    }
    Ok(None)
}

/// The customer's name: kept with the record until the owner decides, then with the sale.
async fn name_on_bag(
    record: &PhoneRecord,
    stored: Option<&Sale>,
) -> laravel::Result<Option<String>> {
    let Some(sale) = stored else {
        return Ok(HeldName::find(record.id).await?.map(|held| held.name));
    };
    Ok(SaleName::find(sale.id).await?.map(|given| given.name))
}
