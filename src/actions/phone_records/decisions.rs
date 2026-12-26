//! The owner's answer to a held record (013 AS6-4, contracts/owner-web.md `held-records`). One they
//! accept is stored as it was made, at the time it was made; one that still cannot be stored stays
//! held.

use laravel::db;
use laravel::http::StatusCode;
use laravel::model::create;
use laravel::validation::InvalidInput;

use super::{Reference, Work, apply, held, known, order_named};
use crate::actions::{Accepted, Made, Refusal};
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, HeldDecision, HeldOutcome, HeldReason, NewAuditEntry,
    Phone, PhoneRecord, RecordKind, Shop, User,
};
use crate::services::{phone_ledger, queue_news};
use crate::support::{on_heap, shop_time, transaction};

const CANNOT: &str = "The server cannot store it.";

pub struct Answer {
    pub outcome: HeldOutcome,
    pub reason: String,
    /// Also when it has another problem that the owner may allow.
    pub anyway: bool,
}

/// Stores the owner's answer to `record`, and with an acceptance what the record asks for: `work`,
/// None when it cannot be read.
pub async fn decide(
    owner: &User,
    record: &PhoneRecord,
    work: Option<Work>,
    answer: &Answer,
    now_ms: i64,
) -> laravel::Result<HeldDecision> {
    refuse_second(record, now_ms).await?;
    let store = transaction::write(async || {
        let decision = write(owner, record, answer, now_ms).await?;
        let work = held::with_name(record, work).await?;
        match (answer.outcome, &work) {
            (HeldOutcome::Accept, _) => on_heap(|| accept(owner, record, work, answer)).await?,
            (HeldOutcome::Refuse, Some(Work::Photos { order, .. })) => {
                tell_refused(record, order).await?;
            }
            (HeldOutcome::Refuse, _) => {}
        }
        Ok(decision)
    });
    match store.await {
        // Another answer to the same record won the race.
        Err(error) if db::is_unique_violation(&error) => {
            refuse_second(record, now_ms).await?;
            Err(cannot_store(error))
        }
        Err(error) => Err(cannot_store(error)),
        decision => decision,
    }
}

/// The tablets mark an item whose change waits, until it is decided (021).
async fn tell_refused(record: &PhoneRecord, order: &Reference) -> laravel::Result<()> {
    let phone = Phone::find_or_fail(record.phone_id).await?;
    match order_named(&phone, order).await {
        Ok(order) => queue_news::after_save(&order).await,
        Err(error) if error.status() == StatusCode::NOT_FOUND => Ok(()),
        Err(error) => Err(error),
    }
}

async fn refuse_second(record: &PhoneRecord, now_ms: i64) -> laravel::Result<()> {
    let Some(first) = decision_of(record).await? else {
        return Ok(());
    };
    let who = User::find_or_fail(first.decided_by).await?.username;
    let shop = Shop::find_or_fail(record.shop_id).await?;
    let when = shop_time::clock_text(first.ts_ms, now_ms, &shop.time_zone)?;
    let did = match first.outcome {
        HeldOutcome::Accept => "accepted",
        HeldOutcome::Refuse => "refused",
    };
    Err(Refusal::conflict(
        "decided",
        "_form",
        format!("{who} {did} this at {when}."),
    ))
}

async fn decision_of(record: &PhoneRecord) -> laravel::Result<Option<HeldDecision>> {
    HeldDecision::query()
        .filter(HeldDecision::record_id.eq(record.id))
        .first()
        .await
}

async fn write(
    owner: &User,
    record: &PhoneRecord,
    answer: &Answer,
    now_ms: i64,
) -> laravel::Result<HeldDecision> {
    let decision = create!(HeldDecision {
        shop_id: record.shop_id,
        record_id: record.id,
        outcome: answer.outcome,
        reason: answer.reason.trim().to_owned(),
        decided_by: owner.id,
        ts_ms: now_ms,
    })
    .await?;
    AuditEntry::append(NewAuditEntry {
        actor: Some(owner.id),
        shop: Some(record.shop_id),
        entity: AuditEntity::PhoneRecord,
        entity_id: record.id,
        action: match answer.outcome {
            HeldOutcome::Accept => AuditAction::Accept,
            HeldOutcome::Refuse => AuditAction::Refuse,
        },
        data: phone_ledger::decision_data(&decision),
    })
    .await?;
    Ok(decision)
}

async fn accept(
    owner: &User,
    record: &PhoneRecord,
    work: Option<Work>,
    answer: &Answer,
) -> laravel::Result<()> {
    let refuse = |why: String| Err(Refusal::invalid("outcome", why));
    let Some(work) = work else {
        return refuse("The server cannot read this record, so it cannot be stored.".into());
    };
    let Some(user) = record.user_id else {
        return refuse("It names no attendant of this shop, so it cannot be stored.".into());
    };
    let phone = Phone::find_or_fail(record.phone_id).await?;
    if let Some(why) = parent_missing(record, &phone).await? {
        return refuse(why);
    }
    let user = User::find_or_fail(user).await?;
    let mut despite: Vec<HeldReason> = record.held_reason.into_iter().collect();
    if answer.anyway {
        despite.extend([
            HeldReason::ReferenceUsed,
            HeldReason::UnknownPrice,
            HeldReason::UnknownParts,
            HeldReason::NotPaid,
            HeldReason::CannotStore,
        ]);
    }
    let accepted = Accepted {
        by: owner.id,
        reason: answer.reason.trim().to_owned(),
        despite,
    };
    let made = Made::of(record, Some(accepted));
    on_heap(|| apply::apply(&phone, &user, work, &made, None)).await
}

/// Why the record that `record` belongs to is not on the server.
async fn parent_missing(record: &PhoneRecord, phone: &Phone) -> laravel::Result<Option<String>> {
    let Some(key) = &record.waits_for_key else {
        return Ok(None);
    };
    let Some(parent) = known(phone.id, key).await? else {
        return Ok(None);
    };
    let what = match parent.kind {
        Some(RecordKind::ShiftOpen) => "shift",
        Some(RecordKind::Payment) => "payment",
        Some(RecordKind::Queue) => "step",
        _ => "sale",
    };
    Ok(match decision_of(&parent).await?.map(|d| d.outcome) {
        Some(HeldOutcome::Accept) => None,
        Some(HeldOutcome::Refuse) => Some(format!("The {what} it belongs to was refused.")),
        None => Some(format!("Decide the {what} it belongs to first.")),
    })
}

/// What refused it, as an error on the owner's answer; the error itself when the server is at fault.
fn cannot_store(error: laravel::Error) -> laravel::Error {
    if let Some(refusal) = error.downcast_ref::<Refusal>() {
        return Refusal::conflict(refusal.code, "outcome", refusal.message.clone());
    }
    if let Some(input) = error.downcast_ref::<InvalidInput>() {
        let why = input.errors().values().flatten().next();
        let why = why.map_or(CANNOT, String::as_str);
        return Refusal::invalid("outcome", why);
    }
    if held::refused_by_rule(&error) || held::refused_by_database(&error) {
        return Refusal::invalid("outcome", CANNOT);
    }
    error
}
