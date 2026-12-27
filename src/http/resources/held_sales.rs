//! A held sale as the owner reads it: what the tablet sold, and the price or the parts that its item
//! never had.

use std::collections::HashMap;
use std::iter;

use laravel::str::Uuid;
use serde::Serialize;

use super::held_contents::{HeldContent, Read, SaleRef, items, name};
use super::held_misfits::{wrong_parts, wrong_price};
use super::held_records::money;
use super::sale_payments::Details;
use super::{MoneyResource, SalePaymentResource};
use crate::actions::sale_add_ons::NewAddOn;
use crate::actions::sale_asks::{Lack, Sold, lacking};
use crate::actions::sale_payments::{self, NewPayment};
use crate::actions::sale_photos::Taken;
use crate::actions::sales::{NewLine, NewSale};
use crate::actions::single_items::{AskingAddOn, SingleItems};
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
    /// What was taken with its single items (024).
    pub add_ons: Vec<HeldAddOn>,
}

#[derive(Debug, Serialize)]
pub struct HeldAddOn {
    /// The single item, from 1.
    pub piece: i64,
    pub item_id: Uuid,
    pub item_name: String,
    pub quantity: i64,
    pub unit_price: MoneyResource,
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
            photo_missing: sold.lacks_photo.is_some(),
        }
    }
}

pub(super) async fn read(
    shop: &Shop,
    record: &PhoneRecord,
    sale: NewSale,
) -> laravel::Result<Read> {
    let parts = sale.lines.iter().flat_map(|l| &l.parts).map(|p| p.item_id);
    let add_ons = sale.lines.iter().flat_map(|l| &l.add_ons);
    let sold = sale.lines.iter().map(|l| l.item_id).chain(parts);
    let sold = sold.chain(add_ons.map(|a| a.item_id));
    let items = items(shop, sold.collect()).await?;
    let order_number = sale.order_number;
    let (reason, before) = (record.held_reason, record.made_ms);
    let wrong_price = match reason {
        Some(HeldReason::UnknownPrice) => {
            let shown = sale.lines.iter().flat_map(|l| {
                let add_ons = l.add_ons.iter().map(|a| (a.item_id, a.shown_minor));
                iter::once((l.item_id, l.shown_minor)).chain(add_ons)
            });
            wrong_price(shop, &items, shown.collect(), before).await?
        }
        _ => None,
    };
    let wrong_parts = match reason {
        Some(HeldReason::UnknownParts) => wrong_parts(shop.id, &items, &sale, before).await?,
        _ => None,
    };
    let amounts = sale.lines.iter().flat_map(|l| {
        let add_ons = l.add_ons.iter().map(|a| (a.shown_minor, a.quantity));
        add_ons.chain([(l.shown_minor, l.quantity)])
    });
    let total = total(amounts);
    let Paid {
        stored,
        payment,
        clash,
    } = paid(shop, record, sale.payment, total).await?;
    let name_on_bag = name_on_bag(record, stored.as_ref()).await?;
    let asking: Vec<Sold> = sale.lines.iter().flat_map(asking).collect();
    let name_missing = lacking(&asking, name_on_bag.as_deref()).contains(&Lack::Name);
    let lines = sale.lines.into_iter().map(|l| HeldSaleLine {
        name: name(&items, l.item_id),
        quantity: l.quantity,
        unit_price: money(l.shown_minor, shop),
        taken: line_itself(&l).into(),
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
        add_ons: l
            .add_ons
            .iter()
            .map(|a| HeldAddOn::new(shop, &items, a))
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
            adds_to: None,
            add_ons: Vec::new(),
        }),
        clash,
        wrong_price,
        wrong_parts,
    })
}

pub(super) fn total(amounts: impl Iterator<Item = (i64, i64)>) -> i64 {
    amounts.fold(0_i64, |sum, (price, quantity)| {
        sum.saturating_add(price.saturating_mul(quantity))
    })
}

/// How a held sale was paid.
pub(super) struct Paid {
    /// The sale, once accepted.
    pub stored: Option<Sale>,
    pub payment: SalePaymentResource,
    /// The sale that has its reference already.
    pub clash: Option<SaleRef>,
}

pub(super) async fn paid(
    shop: &Shop,
    record: &PhoneRecord,
    payment: NewPayment,
    total: i64,
) -> laravel::Result<Paid> {
    let stored = Sale::recorded_on(record.phone_id, &record.record_key).await?;
    let details = stored.iter().map(Details::from).collect();
    let known = SalePaymentResource::by_receipt(details, &shop.currency).await?;
    let payment = match known.into_values().next() {
        Some(payment) => payment,
        None => SalePaymentResource::held(shop, record, payment, total).await?,
    };
    let clash = match &payment.reference {
        Some(number) if record.held_reason == Some(HeldReason::ReferenceUsed) => {
            sale_payments::live_with_reference(shop.id, number).await?
        }
        _ => None,
    };
    Ok(Paid {
        stored,
        payment,
        clash: clash.map(|s| SaleRef::new(&s, shop)).transpose()?,
    })
}

impl HeldAddOn {
    pub(super) fn new(shop: &Shop, items: &HashMap<Uuid, CatalogueItem>, sent: &NewAddOn) -> Self {
        Self {
            piece: sent.piece,
            item_id: sent.item_id,
            item_name: name(items, sent.item_id),
            quantity: sent.quantity,
            unit_price: money(sent.shown_minor, shop),
        }
    }
}

/// What `line` and its parts were asked for, and what they got.
fn asking(line: &NewLine) -> impl Iterator<Item = Sold> {
    let parts = line.parts.iter();
    let parts = parts.map(|p| held(p.asked, line.quantity * p.quantity, &p.taken));
    parts.chain([line_itself(line)])
}

/// `line` itself, with what was taken with it.
fn line_itself(line: &NewLine) -> Sold {
    let add_ons = line.add_ons.iter().map(|add_on| AskingAddOn {
        piece: add_on.piece,
        asked: add_on.asked.unwrap_or(AskedFor::NOTHING),
        no_photo: add_on.no_photo,
    });
    let of = SingleItems {
        asked: line.asked.unwrap_or(AskedFor::NOTHING),
        pieces: line.quantity,
        add_ons: add_ons.collect(),
    };
    Sold::new(&of, &line.taken)
}

fn held(asked: Option<AskedFor>, pieces: i64, taken: &Taken) -> Sold {
    let asked = asked.unwrap_or(AskedFor::NOTHING);
    Sold::new(&SingleItems::alone(asked, pieces), taken)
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
