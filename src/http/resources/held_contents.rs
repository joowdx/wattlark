//! What a held record says, read back from what the tablet sent, with what the owner needs to
//! judge it.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::held_orders::{self, HeldOrder, HeldStep};
use super::held_records::money;
use super::{MoneyResource, SalePaymentResource};
use crate::actions::phone_records::{Reference, Work};
use crate::actions::sale_payments;
use crate::actions::sales::NewSale;
use crate::actions::stock::{NewStock, Submission};
use crate::http::requests::records::read_back;
use crate::models::{
    CatalogueItem, HeldName, HeldReason, Order, OrderName, PhoneRecord, Sale, Shop, WriteOffReason,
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
        #[serde(flatten)]
        payment: SalePaymentResource,
        /// The stored sale, once accepted.
        sale_id: Option<Uuid>,
        /// The number and the name on the bag of a wash or a dry.
        order_number: Option<i64>,
        name: Option<String>,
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
    Queue {
        /// None while the sale that makes it is held.
        order: Option<HeldOrder>,
        /// The name that the record gives the order.
        name: Option<String>,
        steps: Vec<HeldStep>,
    },
    Payment {
        #[serde(flatten)]
        payment: SalePaymentResource,
        /// The stored payment, once accepted.
        payment_id: Option<Uuid>,
        order: Option<HeldOrder>,
        amount: MoneyResource,
    },
    PaymentUndo {
        reason: String,
        order: Option<HeldOrder>,
        /// None while the payment itself is held.
        amount: Option<MoneyResource>,
    },
}

#[derive(Debug, Serialize)]
pub struct HeldSaleLine {
    pub name: String,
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
        Work::Queue(new) => held_orders::read_marks(shop, record, new).await?,
        Work::Payment { order, payment, .. } => {
            return held_orders::read_payment(shop, record, &order, payment).await;
        }
        Work::PaymentUndo { payment, reason } => {
            held_orders::read_undo(shop, record, &payment, reason).await?
        }
    };
    Ok(Read {
        content: Some(content),
        ..Read::default()
    })
}

async fn read_sale(shop: &Shop, record: &PhoneRecord, sale: NewSale) -> laravel::Result<Read> {
    let items = items(shop, sale.lines.iter().map(|l| l.item_id).collect()).await?;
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
    let lines = sale.lines.into_iter().map(|l| HeldSaleLine {
        name: name(&items, l.item_id),
        quantity: l.quantity,
        unit_price: money(l.shown_minor, shop),
    });
    Ok(Read {
        content: Some(HeldContent::Sale {
            payment,
            name: name_on_bag(record, stored.as_ref()).await?,
            sale_id: stored.map(|s| s.id),
            order_number,
            total: money(total, shop),
            lines: lines.collect(),
        }),
        clash: clash.map(|s| SaleRef::new(&s, shop)).transpose()?,
        wrong_price,
    })
}

/// The customer's name: kept with the record until the owner decides, then with the order.
async fn name_on_bag(
    record: &PhoneRecord,
    stored: Option<&Sale>,
) -> laravel::Result<Option<String>> {
    let Some(sale) = stored else {
        return Ok(HeldName::find(record.id).await?.map(|held| held.name));
    };
    let order = Order::of_sale(sale.id).await?;
    let names = OrderName::of(order.map(|o| o.id)).await?;
    Ok(names.into_values().next())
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
    pub(super) fn new(sale: &Sale, shop: &Shop) -> laravel::Result<Self> {
        let local = shop_time::local_text(sale.ts_ms, &shop.time_zone)?;
        Ok(Self {
            ts_ms: sale.ts_ms,
            total: money(sale.total_minor, shop),
            shift_id: sale.shift_id,
            date: local[..10].to_owned(),
        })
    }
}
