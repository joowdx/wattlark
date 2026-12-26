//! What a held record says, read back from what the tablet sent, with what the owner needs to
//! judge it.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::held_additions::{self, HeldAddition};
use super::held_misfits::{WrongParts, WrongPrice};
use super::held_orders::{self, HeldOrder, HeldStep};
use super::held_records::money;
use super::held_sales::{self, HeldSaleLine};
use super::{MoneyResource, SalePaymentResource};
use crate::actions::phone_records::{Reference, Work};
use crate::actions::stock::{NewStock, Submission};
use crate::http::requests::records::read_back;
use crate::models::{CatalogueItem, PhoneRecord, PhotoChange, Sale, Shop, WriteOffReason};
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
        /// The number and the name on the bag of an order.
        order_number: Option<i64>,
        name: Option<String>,
        /// One was required, and the tablet sent none (021).
        name_missing: bool,
        total: MoneyResource,
        lines: Vec<HeldSaleLine>,
        /// The order that it adds to (024); it has no lines then. None also while that one's own sale
        /// is held.
        adds_to: Option<HeldOrder>,
        add_ons: Vec<HeldAddition>,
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
    Photos {
        /// None while the sale that makes it is held.
        order: Option<HeldOrder>,
        change: PhotoChange,
        /// The single item, by its number where the order has more than one.
        item: Option<String>,
        /// The rule that refused it, or `sale_voided`.
        why: Option<&'static str>,
        /// The work has started, so it cannot be accepted now.
        undo_first: bool,
    },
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

#[derive(Default)]
pub(super) struct Read {
    pub content: Option<HeldContent>,
    pub clash: Option<SaleRef>,
    pub wrong_price: Option<WrongPrice>,
    pub wrong_parts: Option<WrongParts>,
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
        Work::Sale { sale, .. } => return held_sales::read(shop, record, sale).await,
        Work::Addition {
            order, addition, ..
        } => return held_additions::read(shop, record, &order, addition).await,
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
        Work::Photos { order, change } => held_orders::read_photos(record, &order, &change).await?,
    };
    Ok(Read {
        content: Some(content),
        ..Read::default()
    })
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

pub(super) async fn items(
    shop: &Shop,
    ids: Vec<Uuid>,
) -> laravel::Result<HashMap<Uuid, CatalogueItem>> {
    let items = CatalogueItem::query()
        .filter(CatalogueItem::shop_id.eq(shop.id))
        .filter(CatalogueItem::id.is_in(ids))
        .get()
        .await?;
    Ok(items.into_iter().map(|i| (i.id, i)).collect())
}

pub(super) fn name(items: &HashMap<Uuid, CatalogueItem>, id: Uuid) -> String {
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
