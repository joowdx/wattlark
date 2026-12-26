//! A record from a tablet (013 research R4, contracts/device-records.md `POST /records`): made with
//! its attendant waiting for the answer, or made earlier and sent when the server was back. It is
//! kept once per key. One that waited is never lost: when it cannot be stored it is held for the
//! owner.

mod apply;
mod decisions;
mod held;
mod orders;
mod references;
mod signed;

use laravel::db;
use laravel::model::create;
use laravel::str::Uuid;

use held::refused_by_rule;
use signed::{made, named_attendant, signed_by};

use super::later_payments::NewLaterPayment;
use super::order_additions::NewAddition;
use super::photo_changes::NewPhotoChange;
use super::sales::NewSale;
use super::stock::NewStock;
use super::{Made, Refusal};
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, HeldReason, NewAuditEntry, Phone, PhoneRecord,
    PhoneSession, PhoneSignIn, RecordKind, RecordOutcome, User,
};
use crate::services::phone_ledger;
use crate::support::{Money, on_heap, transaction};

pub use decisions::{Answer as OwnersAnswer, decide};
pub use orders::{Marks, NewMarks};
pub use references::Reference;
pub(crate) use references::order as order_named;

/// A record as it arrived. What could not be read is missing, so it can still be held.
#[derive(Clone)]
pub struct Sent {
    pub seq: i64,
    pub key: String,
    pub kind: Option<RecordKind>,
    pub sign_in_id: Option<Uuid>,
    pub attendant: Option<Uuid>,
    pub made_ms: Option<i64>,
    pub time_certain: bool,
    /// The customer's name that came with it, which never goes into `payload`.
    pub name: Option<String>,
    /// All else that the tablet sent for it, as JSON.
    pub payload: String,
    /// What to record; None when the data cannot be read.
    pub work: Option<Work>,
}

#[derive(Clone)]
pub enum Work {
    ShiftOpen {
        float: Money,
    },
    ShiftClose {
        shift: Reference,
        counted: Money,
    },
    Sale {
        shift: Reference,
        sale: NewSale,
    },
    /// A sale that adds to an order (024).
    Addition {
        shift: Reference,
        order: Reference,
        addition: NewAddition,
    },
    VoidRequest {
        sale: Reference,
        reason: String,
    },
    Stock(NewStock),
    Queue(NewMarks),
    Payment {
        order: Reference,
        shift: Reference,
        /// Those of the order that it pays; the first one when empty.
        sales: Vec<Reference>,
        payment: NewLaterPayment,
    },
    PaymentUndo {
        payment: Reference,
        reason: String,
    },
    Photos {
        order: Reference,
        change: NewPhotoChange,
    },
}

impl Work {
    /// Gives it the customer's name, which is never part of what is kept of a record. False when it
    /// has no place for one.
    pub fn give_name(&mut self, name: Option<String>) -> bool {
        match self {
            Self::Sale { sale, .. } => sale.name = name,
            Self::Queue(NewMarks {
                marks: Marks::Named(place),
                ..
            }) => *place = name,
            _ => return false,
        }
        true
    }
}

pub enum Answer {
    /// On the server, stored or held.
    Kept(Box<PhoneRecord>),
    /// It arrived before a rebuild, and only the copy has it.
    Earlier,
    /// Only for an attendant who waits; nothing was stored.
    Refused(laravel::Error),
}

/// The record `phone` sent before under `key`.
pub async fn known(phone: Uuid, key: &str) -> laravel::Result<Option<PhoneRecord>> {
    PhoneRecord::query()
        .filter(PhoneRecord::phone_id.eq(phone))
        .filter(PhoneRecord::record_key.eq(key.to_owned()))
        .first()
        .await
}

/// Whether the record of `phone` under `key` arrived already, also if that was before a rebuild.
pub async fn arrived(phone: Uuid, key: &str) -> laravel::Result<bool> {
    Ok(known(phone, key).await?.is_some() || came_earlier(phone, key).await?)
}

/// Whether it arrived before a rebuild, so that only the copy has it (017 AS3-3).
pub async fn came_earlier(phone: Uuid, key: &str) -> laravel::Result<bool> {
    let found = db::query!(
        "SELECT EXISTS (SELECT 1 FROM earlier_records WHERE phone_id = {phone} AND record_key = {key})"
    );
    Ok(found.scalar::<i64>().await? == Some(1))
}

/// The highest number received from `phone`, before a rebuild or after it; 0 when there is none.
pub async fn last_seq(phone: Uuid) -> laravel::Result<i64> {
    let before = Phone::find_or_fail(phone).await?.records_before;
    let last = PhoneRecord::query()
        .filter(PhoneRecord::phone_id.eq(phone))
        .order_by(PhoneRecord::seq.desc())
        .first()
        .await?;
    Ok(last.map_or(before, |row| row.seq.max(before)))
}

/// Keeps one record. `session` is that of the attendant who waits for the answer; None for a record
/// that waited on the tablet.
pub async fn take(
    phone: &Phone,
    sent: Sent,
    session: Option<&PhoneSession>,
) -> laravel::Result<Answer> {
    if let Some(row) = known(phone.id, &sent.key).await? {
        return Ok(Answer::Kept(Box::new(row)));
    }
    if came_earlier(phone.id, &sent.key).await? {
        return Ok(Answer::Earlier);
    }
    if session.is_some_and(|s| {
        s.sign_in_id.is_none()
            || s.sign_in_id != sent.sign_in_id
            || Some(s.user_id) != sent.attendant
    }) {
        return Err(Refusal::unauthorized("no_session", "sign in again"));
    }
    let key = sent.key.clone();
    match transaction::write(async || on_heap(|| keep(phone, sent, session)).await).await {
        Ok(row) => Ok(Answer::Kept(Box::new(row))),
        // The same record won a race with this request.
        Err(error) if db::is_unique_violation(&error) => known(phone.id, &key)
            .await?
            .map(|row| Answer::Kept(Box::new(row)))
            .ok_or(error),
        Err(error) if session.is_some() && refused_by_rule(&error) => Ok(Answer::Refused(error)),
        Err(error) => Err(error),
    }
}

async fn keep(
    phone: &Phone,
    sent: Sent,
    session: Option<&PhoneSession>,
) -> laravel::Result<PhoneRecord> {
    let made = made(phone, &sent, session.is_some()).await?;
    let by = signed_by(phone, &sent, &made).await?;
    let new = New {
        phone,
        kind: sent.kind,
        by: by.as_ref(),
        made: &made,
        named: named_attendant(phone, &sent).await?,
        names: sent.work.as_ref().map(held::named_keys).unwrap_or_default(),
        name: sent.name,
        payload: sent.payload,
    };
    let reason = match (sent.work, &by) {
        (None, _) => HeldReason::Unreadable,
        (Some(_), None) => HeldReason::UnknownSignIn,
        (Some(work), Some((_, user))) => {
            if session.is_none()
                && let Some(reason) = held::owners_change(phone, user, &made).await?
            {
                return new.hold(reason).await;
            }
            // A savepoint: what a refused record wrote goes, and the record itself is still held.
            let stored = transaction::write(async || {
                let row = new.insert(None).await?;
                on_heap(|| apply::apply(phone, user, work, &made, session)).await?;
                Ok(row)
            })
            .await;
            match stored {
                Err(error) if session.is_none() => held::why(error)?,
                other => return other,
            }
        }
    };
    new.hold(reason).await
}

struct New<'a> {
    phone: &'a Phone,
    kind: Option<RecordKind>,
    by: Option<&'a (PhoneSignIn, User)>,
    /// Whom it says made it, also when they never signed in here.
    named: Option<Uuid>,
    made: &'a Made,
    /// The keys of the records it names.
    names: Vec<String>,
    name: Option<String>,
    payload: String,
}

impl New<'_> {
    async fn hold(&self, reason: HeldReason) -> laravel::Result<PhoneRecord> {
        let parent = held::parent(self.phone, &self.names).await?;
        let reason = match reason {
            HeldReason::CannotStore if parent.is_some() => HeldReason::WaitsForHeld,
            other => other,
        };
        let row = self.insert(Some((reason, parent))).await?;
        if let Some(name) = &self.name {
            held::keep_name(&row, name).await?;
        }
        AuditEntry::append(NewAuditEntry {
            actor: self.by.map(|(_, user)| user.id),
            shop: Some(row.shop_id),
            entity: AuditEntity::PhoneRecord,
            entity_id: row.id,
            action: AuditAction::Hold,
            data: phone_ledger::held_data(&row),
        })
        .await?;
        Ok(row)
    }

    async fn insert(
        &self,
        held: Option<(HeldReason, Option<String>)>,
    ) -> laravel::Result<PhoneRecord> {
        let id = self
            .made
            .record
            .as_ref()
            .expect("a tablet's record is named");
        create!(PhoneRecord {
            shop_id: self.phone.shop_id,
            phone_id: self.phone.id,
            record_key: id.key.clone(),
            seq: id.seq,
            kind: self.kind,
            user_id: self.by.map_or(self.named, |(_, user)| Some(user.id)),
            sign_in_id: self.by.map(|(sign_in, _)| sign_in.id),
            made_ms: self.made.ms,
            time_certain: self.made.certain,
            arrived_ms: self.made.arrived_ms,
            payload: self.payload.clone(),
            outcome: match &held {
                None => RecordOutcome::Stored,
                Some(_) => RecordOutcome::Held,
            },
            held_reason: held.as_ref().map(|h| h.0),
            waits_for_key: held.and_then(|h| h.1),
        })
        .await
    }
}
