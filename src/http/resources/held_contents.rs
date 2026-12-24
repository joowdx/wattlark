//! What a held record says, read back from what the tablet sent, with what the owner needs to
//! judge it.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::MoneyResource;
use super::held_records::money;
use crate::actions::phone_records::{Reference, Work};
use crate::actions::sale_payments::{self, NewPayment};
use crate::actions::sales::NewSale;
use crate::actions::stock::{NewStock, Submission};
use crate::http::requests::records::read_back;
use crate::models::{
    CatalogueItem, HeldReason, Machine, Payment, PaymentMethodVersion, PhoneRecord, Sale, Shop,
    WriteOffReason,
};
use crate::support::shop_time;

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum HeldContent {
    ShiftOpen {
        opening_float: MoneyResource,
    },
    ShiftClose {
        counted: MoneyResource,
    },
    Sale {
        payment: Payment,
        method: Option<String>,
        reference: Option<String>,
        total: MoneyResource,
        lines: Vec<HeldSaleLine>,
    },
    VoidRequest {
        reason: String,
        /// None while the sale itself is held.
        sale: Option<SaleRef>,
    },
    Stock {
        kind: Submission,
        lines: Vec<HeldStockLine>,
    },
}

#[derive(Debug, Serialize)]
pub struct HeldSaleLine {
    pub name: String,
    pub machine: Option<String>,
    pub quantity: i64,
    pub unit_price: MoneyResource,
}

#[derive(Debug, Serialize)]
pub struct HeldStockLine {
    pub name: String,
    pub quantity: Option<i64>,
    pub counted: Option<i64>,
    pub reason: Option<WriteOffReason>,
    pub note: Option<String>,
}

/// A stored sale and the page it is on: its shift's, or that day's owner sales.
#[derive(Debug, Serialize)]
pub struct SaleRef {
    pub ts_ms: i64,
    pub total: MoneyResource,
    pub shift_id: Option<Uuid>,
    pub date: String,
}

#[derive(Debug, Serialize)]
pub struct WrongPrice {
    pub item: String,
    pub price: MoneyResource,
}

#[derive(Default)]
pub(super) struct Read {
    pub content: Option<HeldContent>,
    pub clash: Option<SaleRef>,
    pub wrong_price: Option<WrongPrice>,
}

pub(super) async fn read(shop: &Shop, record: &PhoneRecord) -> laravel::Result<Read> {
    let Some(work) = read_back(&record.payload).await? else {
        return Ok(Read::default());
    };
    let content = match work {
        Work::ShiftOpen { float } => HeldContent::ShiftOpen {
            opening_float: money(float.0, shop),
        },
        Work::ShiftClose { counted, .. } => HeldContent::ShiftClose {
            counted: money(counted.0, shop),
        },
        Work::Sale { sale, .. } => return read_sale(shop, record, sale).await,
        Work::VoidRequest { sale, reason } => {
            let sale = match sale {
                Reference::Id(id) => Sale::query().filter(Sale::id.eq(id)),
                Reference::Key(key) => Sale::query()
                    .filter(Sale::phone_id.eq(record.phone_id))
                    .filter(Sale::submit_key.eq(key)),
            };
            let sale = sale.filter(Sale::shop_id.eq(shop.id)).first().await?;
            HeldContent::VoidRequest {
                reason,
                sale: sale.map(|s| SaleRef::new(&s, shop)).transpose()?,
            }
        }
        Work::Stock(new) => read_stock(shop, new).await?,
    };
    Ok(Read {
        content: Some(content),
        ..Read::default()
    })
}

async fn read_sale(shop: &Shop, record: &PhoneRecord, sale: NewSale) -> laravel::Result<Read> {
    let items = items(shop, sale.lines.iter().map(|l| l.item_id).collect()).await?;
    let machines = sale.lines.iter().filter_map(|l| l.machine_id);
    let machines: HashMap<Uuid, String> = Machine::query()
        .filter(Machine::shop_id.eq(shop.id))
        .filter(Machine::id.is_in(machines.collect::<Vec<_>>()))
        .get()
        .await?
        .into_iter()
        .map(|m| (m.id, m.name))
        .collect();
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
    let (payment, method, reference) = read_payment(shop, sale.payment).await?;
    let clash = match &reference {
        Some(number) if record.held_reason == Some(HeldReason::ReferenceUsed) => {
            sale_payments::live_with_reference(shop.id, number.trim()).await?
        }
        _ => None,
    };
    let total = sale.lines.iter().fold(0_i64, |sum, l| {
        sum.saturating_add(l.shown_minor.saturating_mul(l.quantity))
    });
    let lines = sale.lines.into_iter().map(|l| HeldSaleLine {
        name: name(&items, l.item_id),
        machine: l.machine_id.and_then(|id| machines.get(&id).cloned()),
        quantity: l.quantity,
        unit_price: money(l.shown_minor, shop),
    });
    Ok(Read {
        content: Some(HeldContent::Sale {
            payment,
            method,
            reference,
            total: money(total, shop),
            lines: lines.collect(),
        }),
        clash: clash.map(|s| SaleRef::new(&s, shop)).transpose()?,
        wrong_price,
    })
}

/// How it was paid, the method's name then, and the reference number.
async fn read_payment(
    shop: &Shop,
    payment: NewPayment,
) -> laravel::Result<(Payment, Option<String>, Option<String>)> {
    let NewPayment::Method {
        version, reference, ..
    } = payment
    else {
        return Ok((Payment::Cash, None, None));
    };
    let version = PaymentMethodVersion::find(version).await?;
    let version = version.filter(|v| v.shop_id == shop.id);
    let name = version.map(|v| v.name);
    Ok((Payment::Method, name, reference.map(|r| r.number)))
}

async fn read_stock(shop: &Shop, new: NewStock) -> laravel::Result<HeldContent> {
    let items = items(shop, new.lines.iter().map(|l| l.item_id).collect()).await?;
    let lines = new.lines.into_iter().map(|l| HeldStockLine {
        name: name(&items, l.item_id),
        quantity: l.quantity,
        counted: l.counted,
        reason: l.reason,
        note: l.note,
    });
    Ok(HeldContent::Stock {
        kind: new.kind,
        lines: lines.collect(),
    })
}

async fn items(shop: &Shop, ids: Vec<Uuid>) -> laravel::Result<HashMap<Uuid, CatalogueItem>> {
    let items = CatalogueItem::query()
        .filter(CatalogueItem::shop_id.eq(shop.id))
        .filter(CatalogueItem::id.is_in(ids))
        .get()
        .await?;
    Ok(items.into_iter().map(|i| (i.id, i)).collect())
}

fn name(items: &HashMap<Uuid, CatalogueItem>, id: Uuid) -> String {
    let known = items.get(&id).map(|i| i.name.clone());
    known.unwrap_or_else(|| "Unknown item".to_owned())
}

impl SaleRef {
    fn new(sale: &Sale, shop: &Shop) -> laravel::Result<Self> {
        let local = shop_time::local_text(sale.ts_ms, &shop.time_zone)?;
        Ok(Self {
            ts_ms: sale.ts_ms,
            total: money(sale.total_minor, shop),
            shift_id: sale.shift_id,
            date: local[..10].to_owned(),
        })
    }
}
