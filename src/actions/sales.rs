//! Recording a sale (003 AS1-2 to AS1-4, AS1-8). A sale is stored once per `submit_key` (research
//! R6), at the price the counter showed (R7), each machine service on one active machine of its
//! kind, and a GCash reference on one live sale only (R10).

use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::str::Uuid;

use super::Refusal;
use super::sale_pricing::price_lines;
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, NewAuditEntry, Payment, Sale, SaleLine, SaleState, Shift,
    Shop, StockEntry, StockType, User, VoidHistory,
};
use crate::services::{sales_ledger, stock_ledger};
use crate::support::{Money, shop_time};

pub struct NewSale {
    pub submit_key: String,
    pub payment: Payment,
    pub gcash_ref: Option<String>,
    pub lines: Vec<NewLine>,
}

pub struct NewLine {
    pub item_id: Uuid,
    pub machine_id: Option<Uuid>,
    pub quantity: i64,
    pub shown_minor: i64,
}

/// `phone` is the shop phone the sale came from; None at the browser counter.
pub async fn record(
    actor: &User,
    shift: &Shift,
    new: NewSale,
    phone: Option<Uuid>,
    now_ms: i64,
) -> laravel::Result<Sale> {
    if let Some(sale) = known(shift.shop_id, &new.submit_key).await? {
        return Ok(sale);
    }
    let stored = db::transaction(async |_| store(actor, shift, &new, phone, now_ms).await).await;
    match stored {
        // The same key won a race with this request: answer with the stored sale.
        Err(error) if db::is_unique_violation(&error) => {
            known(shift.shop_id, &new.submit_key).await?.ok_or(error)
        }
        other => other,
    }
}

async fn known(shop: Uuid, key: &str) -> laravel::Result<Option<Sale>> {
    Sale::query()
        .filter(Sale::shop_id.eq(shop))
        .filter(Sale::submit_key.eq(key.to_owned()))
        .first()
        .await
}

async fn store(
    actor: &User,
    shift: &Shift,
    new: &NewSale,
    phone: Option<Uuid>,
    now_ms: i64,
) -> laravel::Result<Sale> {
    let shift = Shift::find(shift.id)
        .await?
        .filter(Shift::is_open)
        .or_abort(404)?;
    let shop = Shop::find(shift.shop_id).await?.or_abort(404)?;
    let priced = price_lines(&shop, &new.lines).await?;
    let gcash_ref = match new.payment {
        Payment::Cash => None,
        Payment::Gcash => new.gcash_ref.as_deref().map(str::trim).map(str::to_owned),
    };
    if let Some(reference) = &gcash_ref {
        refuse_used_reference(&shop, reference, now_ms).await?;
    }
    let total = priced
        .iter()
        .try_fold(Money(0), |sum, line| sum.checked_add(line.total))
        .ok_or_else(|| Refusal::invalid("lines", "This sale is too large to record."))?;
    let sale = create!(Sale {
        shop_id: shop.id,
        shift_id: shift.id,
        recorded_by: actor.id,
        ts_ms: now_ms,
        payment: new.payment,
        gcash_ref: gcash_ref.clone(),
        total_minor: total.0,
        submit_key: new.submit_key.clone(),
        phone_id: phone,
    })
    .await?;
    let mut lines = Vec::with_capacity(priced.len());
    for (no, line) in (1..).zip(priced) {
        lines.push(
            create!(SaleLine {
                shop_id: shop.id,
                sale_id: sale.id,
                line_no: no,
                item_id: line.item.id,
                item_name: line.item.name,
                item_kind: line.item.kind,
                machine_id: line.machine_id,
                quantity: line.quantity,
                unit_price_minor: line.unit.0,
                line_total_minor: line.total.0,
            })
            .await?,
        );
    }
    let stock = sold(&sale, &lines).await?;
    let mut data = sales_ledger::sale_data(&sale, &lines);
    data["stock"] = stock_ledger::many(&stock);
    AuditEntry::append(NewAuditEntry {
        actor: Some(actor.id),
        shop: Some(shop.id),
        entity: AuditEntity::Sale,
        entity_id: sale.id,
        action: AuditAction::Record,
        data,
    })
    .await?;
    Ok(sale)
}

/// One `sold` entry per product line (010 AS3-1); stock may go below zero (AS3-3).
async fn sold(sale: &Sale, lines: &[SaleLine]) -> laravel::Result<Vec<StockEntry>> {
    let mut entries = Vec::new();
    for line in lines.iter().filter(|l| l.item_kind.stocked()) {
        entries.push(
            create!(StockEntry {
                shop_id: sale.shop_id,
                item_id: line.item_id,
                r#type: StockType::Sold,
                delta: -line.quantity,
                sale_id: Some(sale.id),
                recorded_by: sale.recorded_by,
                phone_id: sale.phone_id,
                ts_ms: sale.ts_ms,
            })
            .await?,
        );
    }
    Ok(entries)
}

/// A reference may be on one live sale of the shop: one with no pending or approved void.
async fn refuse_used_reference(shop: &Shop, reference: &str, now_ms: i64) -> laravel::Result<()> {
    let sales = Sale::query()
        .filter(Sale::shop_id.eq(shop.id))
        .filter(Sale::gcash_ref.eq(Some(reference.to_owned())))
        .get()
        .await?;
    let ids: Vec<Uuid> = sales.iter().map(|s| s.id).collect();
    let voids = VoidHistory::of(&ids).await?;
    let live = sales.iter().find(|sale| {
        let state = voids
            .get(&sale.id)
            .map_or(SaleState::Recorded, VoidHistory::state);
        matches!(state, SaleState::Recorded | SaleState::VoidRejected)
    });
    let Some(sale) = live else {
        return Ok(());
    };
    let when = shop_time::clock_text(sale.ts_ms, now_ms, &shop.time_zone)?;
    Err(Refusal::conflict(
        "gcash_ref_used",
        "gcash_ref",
        format!(
            "This reference is already on the {} sale of {when}.",
            Money(sale.total_minor).format(&shop.currency)
        ),
    ))
}
