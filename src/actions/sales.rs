//! Recording a sale (003 AS1-2 to AS1-4, AS1-8). A sale is stored once per `submit_key` (research
//! R6), at the price the counter showed (R7), paid as `sale_payments` allows. An attendant sells into their open
//! shift; the owner sells into whichever is open, or into none (011 research R1).

use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::Value;

use super::places::{Entering, Place};
use super::queue_entries::Submission;
use super::sale_add_ons::{self, NewAddOn};
use super::sale_asks;
use super::sale_packages::{self, NewLinePart};
use super::sale_payments::{self, NewPayment, Paid};
use super::sale_photos::{self, Taken};
use super::sale_pricing::price_lines;
use super::sale_stock;
use super::{Made, Refusal, order_names, orders, receipt_details};
use crate::models::{
    AskedFor, AuditAction, AuditEntity, AuditEntry, NewAuditEntry, Payment, ReceiptDetail, Sale,
    SaleLine, Shop, SoldItem, SoldVariant, StockEntry, StockType, User,
};
use crate::services::{sales_ledger, stock_ledger};
use crate::support::{Money, transaction};

#[derive(Clone)]
pub struct NewSale {
    pub submit_key: String,
    pub payment: NewPayment,
    pub lines: Vec<NewLine>,
    /// The number the tablet gave its order; the web gets one at the sale.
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
    pub taken: Taken,
    /// What was taken with its single items (024).
    pub add_ons: Vec<NewAddOn>,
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

pub(super) async fn known(shop: Uuid, key: &str) -> laravel::Result<Option<Sale>> {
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
    sale_asks::check(&priced, name.as_deref(), made)?;
    sale_stock::check(&shop, &sale_stock::of_lines(&priced), made).await?;
    let paid = sale_payments::check(&shop, &new.payment, made).await?;
    let amounts = priced.iter().flat_map(|line| {
        let add_ons = line.add_ons.iter().map(|add_on| add_on.total);
        add_ons.chain([line.total])
    });
    let total = total(amounts, "lines")?;
    let by = Submission {
        user: actor.id,
        key: &new.submit_key,
        phone,
        made,
    };
    let (sale, receipt) = insert(shop.id, shift.map(|s| s.id), paid, total, &by).await?;
    let mut lines = Vec::with_capacity(priced.len());
    let (mut parts, mut photos, mut add_ons) = (Vec::new(), Vec::new(), Vec::new());
    for (no, sold) in (1..).zip(&priced) {
        let line = create!(SaleLine {
            shop_id: shop.id,
            sale_id: sale.id,
            line_no: no,
            item_id: sold.item.id,
            item_name: sold.item.name.clone(),
            item_kind: sold.item.kind,
            variant: sold.variant.as_ref().map(SoldVariant::column),
            quantity: sold.quantity,
            unit_price_minor: sold.unit.0,
            line_total_minor: sold.total.0,
            tracked: sold.asked.tracked,
            asks_photo: sold.asked.photo,
            no_photo: sold.taken.no_photo,
        })
        .await?;
        let in_it = sale_packages::save(&line, &sold.parts).await?;
        photos.extend(sale_photos::save(&line, &in_it, sold, sale.ts_ms).await?);
        parts.extend(in_it);
        add_ons.extend(sale_add_ons::save(sale.id, &line, &sold.add_ons).await?);
        lines.push(line);
    }
    let mut data = sales_ledger::sale_data(&sale, &lines, &parts, &add_ons, &photos);
    let sold = SoldItem::by_sale(lines, parts, add_ons).remove(&sale.id);
    let sold = sold.unwrap_or_default();
    if sale.payment == Payment::Later && !SoldItem::any_to_do(&sold) {
        let message = "Only a wash, a dry or a tracked service can be paid later.";
        return Err(Refusal::invalid("payment", message));
    }
    let stock = stock_of(&sale, &sold).await?;
    data["asked"] = sale_asks::tell(&priced);
    data["stock"] = stock_ledger::many(&stock);
    tell(&sale, data, receipt, made).await?;
    if let Some(name) = &name {
        order_names::keep(shop.id, sale.id, name, sale.ts_ms).await?;
    }
    orders::make(&sale, &sold, new.order_number, name.is_some(), made).await?;
    Ok(sale)
}

/// What `amounts` come to; an error in `field` when that is more than a sale can hold.
pub(super) fn total(
    amounts: impl IntoIterator<Item = Money>,
    field: &'static str,
) -> laravel::Result<Money> {
    let mut amounts = amounts.into_iter();
    amounts
        .try_fold(Money(0), |sum, amount| sum.checked_add(amount))
        .ok_or_else(|| Refusal::invalid(field, "This sale is too large to record."))
}

/// Stores the sale, and what was read from its receipt.
pub(super) async fn insert(
    shop: Uuid,
    shift: Option<Uuid>,
    paid: Paid,
    total: Money,
    by: &Submission<'_>,
) -> laravel::Result<(Sale, Option<ReceiptDetail>)> {
    let sale = create!(Sale {
        shop_id: shop,
        shift_id: shift,
        recorded_by: by.user,
        ts_ms: by.made.ms,
        arrived_ms: by.made.arrived_ms,
        time_certain: by.made.certain,
        payment: paid.payment,
        payment_version_id: paid.version_id,
        payment_ref: paid.reference,
        ref_source: paid.ref_source,
        ref_read: paid.ref_read,
        photo_sha256: paid.photo_sha256,
        amount_read_minor: paid.amount_read_minor,
        total_minor: total.0,
        submit_key: by.key.to_owned(),
        phone_id: by.phone,
    })
    .await?;
    let kept = receipt_details::Paid {
        shop,
        sale: sale.id,
        later: None,
    };
    let receipt = receipt_details::keep(kept, paid.receipt).await?;
    Ok((sale, receipt))
}

/// Writes the entry of `sale` in the history.
pub(super) async fn tell(
    sale: &Sale,
    mut data: Value,
    receipt: Option<ReceiptDetail>,
    made: &Made,
) -> laravel::Result<()> {
    if let Some(receipt) = &receipt {
        data["receipt"] = sales_ledger::receipt_data(receipt);
    }
    made.stamp(&mut data);
    AuditEntry::append(NewAuditEntry {
        actor: Some(made.actor(sale.recorded_by)),
        shop: Some(sale.shop_id),
        entity: AuditEntity::Sale,
        entity_id: sale.id,
        action: AuditAction::Record,
        data,
    })
    .await?;
    Ok(())
}

/// One `sold` entry for each product sold (010 AS3-1).
pub(super) async fn stock_of(sale: &Sale, sold: &[SoldItem]) -> laravel::Result<Vec<StockEntry>> {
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
                sale_add_on_id: item.taken_with.as_ref().map(|with| with.add_on_id),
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
