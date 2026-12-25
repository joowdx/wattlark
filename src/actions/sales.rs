//! Recording a sale (003 AS1-2 to AS1-4, AS1-8). A sale is stored once per `submit_key` (research
//! R6), at the price the counter showed (R7), paid as `sale_payments` allows. An attendant sells into their open
//! shift; the owner sells into whichever is open, or into none (011 research R1).

use laravel::db;
use laravel::http::StatusCode;
use laravel::model::create;
use laravel::prelude::*;
use laravel::str::Uuid;

use super::places::{Entering, Place};
use super::sale_asks::{self, Lack};
use super::sale_packages::{self, NewLinePart};
use super::sale_payments::{self, NewPayment};
use super::sale_pricing::{Priced, price_lines};
use super::{Made, Refusal, order_names, orders};
use crate::models::{
    AskedFor, AuditAction, AuditEntity, AuditEntry, HeldReason, NewAuditEntry, Payment, Sale,
    SaleLine, Shop, SoldItem, StockEntry, StockType, User,
};
use crate::services::{sales_ledger, stock_ledger};
use crate::support::{Money, transaction};

#[derive(Clone)]
pub struct NewSale {
    pub submit_key: String,
    pub payment: NewPayment,
    pub lines: Vec<NewLine>,
    /// The number the tablet gave the order of its wash or dry; the web gets one at the sale.
    pub order_number: Option<i64>,
    /// The customer's name.
    pub name: Option<String>,
}

#[derive(Clone)]
pub struct NewLine {
    pub item_id: Uuid,
    pub quantity: i64,
    pub shown_minor: i64,
    /// What the seller saw in one package; empty for any other item.
    pub parts: Vec<NewLinePart>,
    /// What the seller was asked for with it; None at the Counter: what the item asks for now.
    pub asked: Option<AskedFor>,
}

/// `phone` is the shop phone the sale came from; None at the browser counter.
pub async fn record(
    actor: &User,
    place: Place<'_>,
    new: NewSale,
    phone: Option<Uuid>,
    made: &Made,
) -> laravel::Result<Sale> {
    if let Some(sale) = known(place.shop(), &new.submit_key).await? {
        return Ok(sale);
    }
    let stored =
        transaction::write(async || Box::pin(store(actor, place, &new, phone, made)).await).await;
    match stored {
        // The same key won a race with this request: answer with the stored sale.
        Err(error) if db::is_unique_violation(&error) => {
            known(place.shop(), &new.submit_key).await?.ok_or(error)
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
    place: Place<'_>,
    new: &NewSale,
    phone: Option<Uuid>,
    made: &Made,
) -> laravel::Result<Sale> {
    let shift = place.shift_for(Entering::Sale, made).await?;
    let shop = Shop::find(place.shop()).await?.or_abort(404)?;
    let priced = price_lines(&shop, &new.lines, made).await?;
    let name = order_names::checked(new.name.clone())?;
    check_name(&priced, name.as_deref(), made)?;
    let paid = sale_payments::check(&shop, &new.payment, made).await?;
    let total = priced
        .iter()
        .try_fold(Money(0), |sum, line| sum.checked_add(line.total))
        .ok_or_else(|| Refusal::invalid("lines", "This sale is too large to record."))?;
    let sale = create!(Sale {
        shop_id: shop.id,
        shift_id: shift.map(|s| s.id),
        recorded_by: actor.id,
        ts_ms: made.ms,
        arrived_ms: made.arrived_ms,
        time_certain: made.certain,
        payment: paid.payment,
        payment_version_id: paid.version_id,
        payment_ref: paid.reference,
        ref_source: paid.ref_source,
        ref_read: paid.ref_read,
        photo_sha256: paid.photo_sha256,
        amount_read_minor: paid.amount_read_minor,
        total_minor: total.0,
        submit_key: new.submit_key.clone(),
        phone_id: phone,
    })
    .await?;
    let asked = sale_asks::tell(&priced);
    let mut lines = Vec::with_capacity(priced.len());
    let mut parts = Vec::new();
    for (no, priced) in (1..).zip(priced) {
        let line = create!(SaleLine {
            shop_id: shop.id,
            sale_id: sale.id,
            line_no: no,
            item_id: priced.item.id,
            item_name: priced.item.name,
            item_kind: priced.item.kind,
            quantity: priced.quantity,
            unit_price_minor: priced.unit.0,
            line_total_minor: priced.total.0,
            tracked: priced.asked.tracked,
        })
        .await?;
        parts.extend(sale_packages::save(&line, priced.parts).await?);
        lines.push(line);
    }
    let mut data = sales_ledger::sale_data(&sale, &lines, &parts);
    let sold = SoldItem::by_sale(lines, parts).remove(&sale.id);
    let sold = sold.unwrap_or_default();
    if sale.payment == Payment::Later && !SoldItem::any_run(&sold) {
        let message = "Only a wash or a dry can be paid later.";
        return Err(Refusal::invalid("payment", message));
    }
    let stock = stock_of(&sale, &sold).await?;
    data["asked"] = asked;
    data["stock"] = stock_ledger::many(&stock);
    made.stamp(&mut data);
    AuditEntry::append(NewAuditEntry {
        actor: Some(made.actor(actor.id)),
        shop: Some(shop.id),
        entity: AuditEntity::Sale,
        entity_id: sale.id,
        action: AuditAction::Record,
        data,
    })
    .await?;
    if let Some(name) = &name {
        order_names::keep(shop.id, sale.id, name, sale.ts_ms).await?;
    }
    orders::make(&sale, &sold, new.order_number, name.is_some(), made).await?;
    Ok(sale)
}

/// The owner may accept a sale that a tablet made without the name it asked for.
fn check_name(lines: &[Priced], name: Option<&str>, made: &Made) -> laravel::Result<()> {
    let lacks = sale_asks::lacking(&sale_asks::sold(lines), name);
    if !lacks.contains(&Lack::Name) || made.accepted_despite(HeldReason::CannotStore) {
        return Ok(());
    }
    let message = "Type the name on the bag.";
    let status = StatusCode::UNPROCESSABLE_ENTITY;
    Err(Refusal::error(status, "name_needed", Some("name"), message))
}

/// One `sold` entry for each product sold (010 AS3-1); stock may go below zero (AS3-3).
async fn stock_of(sale: &Sale, sold: &[SoldItem]) -> laravel::Result<Vec<StockEntry>> {
    let mut entries = Vec::new();
    for item in sold.iter().filter(|i| i.kind.stocked()) {
        entries.push(
            create!(StockEntry {
                shop_id: sale.shop_id,
                item_id: item.item_id,
                r#type: StockType::Sold,
                delta: -item.quantity,
                sale_id: Some(sale.id),
                sale_part_id: item.part_id,
                recorded_by: sale.recorded_by,
                phone_id: sale.phone_id,
                ts_ms: sale.ts_ms,
                arrived_ms: sale.arrived_ms,
                time_certain: sale.time_certain,
            })
            .await?,
        );
    }
    Ok(entries)
}
