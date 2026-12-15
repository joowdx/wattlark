//! Recording a sale (003 AS1-2 to AS1-4, AS1-8). A sale is stored once per `submit_key` (research
//! R6), at the price the counter showed (R7), each machine service on one active machine of its
//! kind, and a GCash reference on one live sale only (R10).

use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::InvalidInput;

use super::Refusal;
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, CatalogueItem, Machine, MachineKind, NewAuditEntry,
    Payment, Sale, SaleLine, SaleState, Shift, Shop, StockEntry, StockType, User, VoidHistory,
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

/// A line that passed every check, ready to store.
struct Priced {
    item: CatalogueItem,
    machine_id: Option<Uuid>,
    quantity: i64,
    unit: Money,
    total: Money,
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

/// Checks every line against the price list and the machines, collecting one error per line.
async fn price_lines(shop: &Shop, lines: &[NewLine]) -> laravel::Result<Vec<Priced>> {
    let mut errors = InvalidInput::new();
    let mut price_changed = false;
    let mut priced = Vec::with_capacity(lines.len());
    for (i, line) in lines.iter().enumerate() {
        let item_field = format!("lines.{i}.item_id");
        let item = CatalogueItem::find(line.item_id)
            .await?
            .filter(|item| item.shop_id == shop.id);
        let Some(item) = item else {
            errors.add(item_field, "Pick an item from the price list.");
            continue;
        };
        if !item.active {
            errors.add(item_field, format!("{} is no longer sold.", item.name));
            continue;
        }
        let Some(price) = item.current_price().await? else {
            errors.add(item_field, format!("{} has no price.", item.name));
            continue;
        };
        let unit = Money(price.price_minor);
        if unit.0 != line.shown_minor {
            let shown = Money(line.shown_minor).format(&shop.currency);
            let now = unit.format(&shop.currency);
            errors.add(item_field, format!("Price changed from {shown} to {now}."));
            price_changed = true;
        }
        if let Err(message) = check_machine(shop, &item, line.machine_id).await? {
            errors.add(format!("lines.{i}.machine_id"), message);
        }
        let Some(total) = unit.checked_mul(line.quantity) else {
            errors.add(format!("lines.{i}.quantity"), "This quantity is too large.");
            continue;
        };
        priced.push(Priced {
            machine_id: line.machine_id,
            quantity: line.quantity,
            unit,
            total,
            item,
        });
    }
    if errors.is_empty() {
        return Ok(priced);
    }
    if price_changed {
        errors.add("_code", "price_changed");
    }
    Err(errors.into())
}

/// `Ok(Err(message))` when the line's machine does not fit its item.
async fn check_machine(
    shop: &Shop,
    item: &CatalogueItem,
    machine: Option<Uuid>,
) -> laravel::Result<Result<(), String>> {
    let Some(kind) = item.kind.machine() else {
        return Ok(match machine {
            None => Ok(()),
            Some(_) => Err(format!("{} is not a machine service.", item.name)),
        });
    };
    let name = match kind {
        MachineKind::Washer => "washer",
        MachineKind::Dryer => "dryer",
    };
    let Some(id) = machine else {
        return Ok(Err(format!("Pick the {name} for {}.", item.name)));
    };
    let fits = Machine::find(id)
        .await?
        .is_some_and(|m| m.shop_id == shop.id && m.active && m.kind == kind);
    Ok(if fits {
        Ok(())
    } else {
        Err(format!("Pick an active {name} of this shop."))
    })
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
