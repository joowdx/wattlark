//! Recording a sale (003 AS1-2 to AS1-4, AS1-8). A sale is stored once per `submit_key` (research
//! R6), at the price the counter showed (R7), each machine service on one active machine of its
//! kind, and a GCash reference on one live sale only (R10). An attendant sells into their open
//! shift; the owner sells into whichever is open, or into none (011 research R1).

use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::str::Uuid;

use super::sale_pricing::price_lines;
use super::{Made, Refusal};
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, HeldReason, NewAuditEntry, Payment, Sale, SaleLine,
    SaleState, Shift, Shop, StockEntry, StockType, User, VoidHistory,
};
use crate::services::{sales_ledger, stock_ledger};
use crate::support::{Money, shop_time, transaction};

#[derive(Clone)]
pub struct NewSale {
    pub submit_key: String,
    pub payment: Payment,
    pub gcash_ref: Option<String>,
    pub lines: Vec<NewLine>,
}

#[derive(Clone)]
pub struct NewLine {
    pub item_id: Uuid,
    pub machine_id: Option<Uuid>,
    pub quantity: i64,
    pub shown_minor: i64,
}

/// Where a sale goes.
#[derive(Clone, Copy)]
pub enum Place<'a> {
    /// The attendant's own shift, open unless the sale was made without the server.
    Shift(&'a Shift),
    /// The owner's Counter: the open shift the page showed, or none. The sale is refused when that
    /// is no longer so, so it never lands where the owner was not told.
    Shown { shop: Uuid, shift: Option<Uuid> },
}

impl Place<'_> {
    fn shop(&self) -> Uuid {
        match self {
            Self::Shift(shift) => shift.shop_id,
            Self::Shown { shop, .. } => *shop,
        }
    }

    /// The shift the sale is stored in; None stores it with no shift.
    async fn shift_for(&self, made: &Made) -> laravel::Result<Option<Shift>> {
        match *self {
            Self::Shift(shift) => {
                let shift = Shift::find(shift.id).await?;
                let shift = shift.filter(|s| s.is_open() || made.waited());
                Ok(Some(shift.or_abort(404)?))
            }
            Self::Shown { shop, shift: shown } => {
                let open = Shift::open_in(shop).await?;
                if open.as_ref().map(|s| s.id) == shown {
                    Ok(open)
                } else {
                    Err(place_changed(shop, shown, open).await?)
                }
            }
        }
    }
}

/// `409 sale_place_changed`, saying where the sale would go now.
async fn place_changed(
    shop: Uuid,
    shown: Option<Uuid>,
    open: Option<Shift>,
) -> laravel::Result<laravel::Error> {
    let message = if let Some(shift) = open {
        format!(
            "{} has opened a shift. This sale will go into it. Record it again to confirm.",
            shift.attendant().await?
        )
    } else {
        let closed = match shown {
            Some(id) => Shift::find(id).await?.filter(|s| s.shop_id == shop),
            None => None,
        };
        let whose = match closed {
            Some(shift) => format!("{}'s", shift.attendant().await?),
            None => "That".to_owned(),
        };
        format!(
            "{whose} shift has closed. This sale will go under your name with no shift. \
             Record it again to confirm."
        )
    };
    Ok(Refusal::conflict("sale_place_changed", "_form", message))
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
    let stored = transaction::write(async || store(actor, place, &new, phone, made).await).await;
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
    let shift = place.shift_for(made).await?;
    let shop = Shop::find(place.shop()).await?.or_abort(404)?;
    let priced = price_lines(&shop, &new.lines, made).await?;
    let gcash_ref = match new.payment {
        Payment::Cash => None,
        Payment::Gcash => new.gcash_ref.as_deref().map(str::trim).map(str::to_owned),
    };
    if let Some(reference) = &gcash_ref
        && !made.accepted_despite(HeldReason::GcashRefUsed)
    {
        refuse_used_reference(&shop, reference, made.arrived_ms).await?;
    }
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
                arrived_ms: sale.arrived_ms,
                time_certain: sale.time_certain,
            })
            .await?,
        );
    }
    Ok(entries)
}

/// A reference may be on one live sale of the shop: one with no pending or approved void.
async fn refuse_used_reference(shop: &Shop, reference: &str, now_ms: i64) -> laravel::Result<()> {
    let Some(sale) = live_with_reference(shop.id, reference).await? else {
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

/// The live sale of `shop` with this GCash reference.
pub async fn live_with_reference(shop: Uuid, reference: &str) -> laravel::Result<Option<Sale>> {
    let sales = Sale::query()
        .filter(Sale::shop_id.eq(shop))
        .filter(Sale::gcash_ref.eq(Some(reference.to_owned())))
        .get()
        .await?;
    let ids: Vec<Uuid> = sales.iter().map(|s| s.id).collect();
    let voids = VoidHistory::of(&ids).await?;
    Ok(sales.into_iter().find(|sale| {
        let state = voids
            .get(&sale.id)
            .map_or(SaleState::Recorded, VoidHistory::state);
        matches!(state, SaleState::Recorded | SaleState::VoidRejected)
    }))
}
