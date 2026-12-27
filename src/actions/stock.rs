//! Manual stock entries (010 AS4, AS5): stock in, write-offs and counts, stored once per
//! `submit_key`, and the owner's reversal of one. Sales and voids write their own entries.

use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::str::Uuid;

use super::{Made, Refusal};
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, CatalogueItem, NewAuditEntry, Shop, StockEntry,
    StockType, User, WriteOffReason,
};
use crate::services::stock_ledger;
use crate::support::transaction;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Submission {
    StockIn,
    WriteOff,
    Count,
}

#[derive(Clone)]
pub struct NewStock {
    pub submit_key: String,
    pub kind: Submission,
    pub lines: Vec<NewStockLine>,
}

#[derive(Clone)]
pub struct NewStockLine {
    pub item_id: Uuid,
    pub quantity: Option<i64>,
    pub counted: Option<i64>,
    pub reason: Option<WriteOffReason>,
    pub note: Option<String>,
}

pub struct Recorded {
    pub entries: Vec<StockEntry>,
    pub repeated: bool,
}

pub async fn record(
    actor: &User,
    shop: &Shop,
    new: NewStock,
    phone: Option<Uuid>,
    made: &Made,
) -> laravel::Result<Recorded> {
    if let Some(recorded) = known(shop.id, &new.submit_key).await? {
        return Ok(recorded);
    }
    let stored = transaction::write(async || store(actor, shop, &new, phone, made).await).await;
    match stored {
        Ok(entries) => Ok(Recorded {
            entries,
            repeated: false,
        }),
        // The same key won a race with this request: answer with what it stored.
        Err(error) if db::is_unique_violation(&error) => {
            known(shop.id, &new.submit_key).await?.ok_or(error)
        }
        Err(error) => Err(error),
    }
}

async fn known(shop: Uuid, key: &str) -> laravel::Result<Option<Recorded>> {
    let entries = StockEntry::query()
        .filter(StockEntry::shop_id.eq(shop))
        .filter(StockEntry::submit_key.eq(key.to_owned()))
        .order_by(StockEntry::line_no)
        .get()
        .await?;
    Ok((!entries.is_empty()).then_some(Recorded {
        entries,
        repeated: true,
    }))
}

async fn store(
    actor: &User,
    shop: &Shop,
    new: &NewStock,
    phone: Option<Uuid>,
    made: &Made,
) -> laravel::Result<Vec<StockEntry>> {
    let mut entries = Vec::with_capacity(new.lines.len());
    for (no, line) in (0..).zip(&new.lines) {
        if new.lines[..no as usize]
            .iter()
            .any(|l| l.item_id == line.item_id)
        {
            return Err(Refusal::invalid("entries", "List each product once."));
        }
        let item = product(shop, line.item_id).await?;
        let (delta, counted, expected) = match new.kind {
            Submission::StockIn => (units(line.quantity)?, None, None),
            Submission::WriteOff => {
                reason_given(line)?;
                (-units(line.quantity)?, None, None)
            }
            Submission::Count => {
                let counted = line
                    .counted
                    .filter(|n| *n >= 0)
                    .ok_or_else(|| Refusal::invalid("entries", "Type the units on the shelf."))?;
                let expected = StockEntry::on_hand(item.id).await?;
                (counted - expected, Some(counted), Some(expected))
            }
        };
        let (kind, action) = match new.kind {
            Submission::StockIn => (StockType::StockIn, AuditAction::StockIn),
            Submission::WriteOff => (StockType::WriteOff, AuditAction::WriteOff),
            Submission::Count => (StockType::Count, AuditAction::Count),
        };
        let entry = create!(StockEntry {
            shop_id: shop.id,
            item_id: item.id,
            r#type: kind,
            delta,
            counted,
            expected,
            reason: line.reason.filter(|_| kind == StockType::WriteOff),
            note: note(&line.note),
            submit_key: Some(new.submit_key.clone()),
            line_no: Some(no + 1),
            recorded_by: actor.id,
            phone_id: phone,
            ts_ms: made.ms,
            arrived_ms: made.arrived_ms,
            time_certain: made.certain,
        })
        .await?;
        audit(actor, &entry, action, made).await?;
        entries.push(entry);
    }
    Ok(entries)
}

/// Puts back what one manual entry changed (AS4-3, FR-010); an entry is reversed once.
pub async fn reverse(
    actor: &User,
    entry: &StockEntry,
    note_text: &str,
    made: &Made,
) -> laravel::Result<StockEntry> {
    let Some(note) = note(&Some(note_text.to_owned())) else {
        return Err(Refusal::invalid("note", "Say why this entry is wrong."));
    };
    let stored = transaction::write(async || {
        let reversal = create!(StockEntry {
            shop_id: entry.shop_id,
            item_id: entry.item_id,
            r#type: StockType::Reversal,
            delta: -entry.delta,
            note: Some(note.clone()),
            reverses_id: Some(entry.id),
            recorded_by: actor.id,
            ts_ms: made.ms,
            arrived_ms: made.arrived_ms,
            time_certain: made.certain,
        })
        .await?;
        audit(actor, &reversal, AuditAction::Reverse, made).await?;
        Ok(reversal)
    })
    .await;
    match stored {
        Err(error) if db::is_unique_violation(&error) => Err(Refusal::conflict(
            "already_reversed",
            "_form",
            "This entry was already reversed.",
        )),
        other => other,
    }
}

async fn audit(
    actor: &User,
    entry: &StockEntry,
    action: AuditAction,
    made: &Made,
) -> laravel::Result<()> {
    let mut data = stock_ledger::stock_data(entry);
    made.stamp(&mut data);
    AuditEntry::append(NewAuditEntry {
        actor: Some(made.actor(actor.id)),
        shop: Some(entry.shop_id),
        entity: AuditEntity::Stock,
        entity_id: entry.id,
        action,
        data,
    })
    .await?;
    Ok(())
}

async fn product(shop: &Shop, id: Uuid) -> laravel::Result<CatalogueItem> {
    CatalogueItem::find(id)
        .await?
        .filter(|item| item.shop_id == shop.id && item.kind.stocked())
        .ok_or_else(|| Refusal::invalid("entries", "Pick a product of this shop."))
        .and_then(|item| match item.dropped_ms {
            None => Ok(item),
            Some(_) => {
                let message = format!("{} was changed meanwhile. Open the list again.", item.name);
                Err(Refusal::invalid("entries", message))
            }
        })
}

fn units(quantity: Option<i64>) -> laravel::Result<i64> {
    quantity
        .filter(|n| *n > 0)
        .ok_or_else(|| Refusal::invalid("entries", "Type a whole number of units above zero."))
}

fn reason_given(line: &NewStockLine) -> laravel::Result<()> {
    match line.reason {
        None => Err(Refusal::invalid(
            "entries",
            "Pick why the stock is written off.",
        )),
        Some(WriteOffReason::Other) if note(&line.note).is_none() => {
            Err(Refusal::invalid("entries", "Say what happened to it."))
        }
        Some(_) => Ok(()),
    }
}

fn note(text: &Option<String>) -> Option<String> {
    text.as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
}
