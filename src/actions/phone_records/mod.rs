//! A record from a tablet (013 research R4, contracts/device-records.md `POST /records`): made with
//! its attendant waiting for the answer, or made earlier and sent when the server was back. It is
//! kept once per key. One that waited is never lost: when it cannot be stored it is held for the
//! owner.

mod apply;
mod decisions;
mod held;
mod references;

use laravel::db;
use laravel::model::create;
use laravel::str::Uuid;

use held::refused_by_rule;

use super::sales::NewSale;
use super::stock::NewStock;
use super::{Made, RecordId, Refusal};
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, HeldReason, NewAuditEntry, Phone, PhoneRecord,
    PhoneSession, PhoneSignIn, RecordKind, RecordOutcome, User,
};
use crate::services::phone_ledger;
use crate::support::{Money, transaction};

pub use decisions::{Answer as OwnersAnswer, decide};
pub use references::Reference;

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
    /// All that the tablet sent for it, as JSON.
    pub payload: String,
    /// What to record; None when the data cannot be read.
    pub work: Option<Work>,
}

#[derive(Clone)]
pub enum Work {
    ShiftOpen { float: Money },
    ShiftClose { shift: Reference, counted: Money },
    Sale { shift: Reference, sale: NewSale },
    VoidRequest { sale: Reference, reason: String },
    Stock(NewStock),
}

pub enum Answer {
    /// On the server, stored or held.
    Kept(Box<PhoneRecord>),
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

/// The highest number stored from `phone`; 0 when there is none.
pub async fn last_seq(phone: Uuid) -> laravel::Result<i64> {
    let last = PhoneRecord::query()
        .filter(PhoneRecord::phone_id.eq(phone))
        .order_by(PhoneRecord::seq.desc())
        .first()
        .await?;
    Ok(last.map_or(0, |row| row.seq))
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
    if session.is_some_and(|s| {
        s.sign_in_id.is_none()
            || s.sign_in_id != sent.sign_in_id
            || Some(s.user_id) != sent.attendant
    }) {
        return Err(Refusal::unauthorized("no_session", "sign in again"));
    }
    let key = sent.key.clone();
    // Boxed, here and below: the actions inside nest deep enough to fill a thread's stack.
    match transaction::write(async || Box::pin(keep(phone, sent, session)).await).await {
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
        waits_for: sent.work.as_ref().and_then(held::named_key),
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
                Box::pin(apply::apply(phone, user, work, &made, session)).await?;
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
    /// The key of the shift or sale it names.
    waits_for: Option<String>,
    payload: String,
}

impl New<'_> {
    async fn hold(&self, reason: HeldReason) -> laravel::Result<PhoneRecord> {
        let parent = held::parent(self.phone, self.waits_for.clone()).await?;
        let reason = match reason {
            HeldReason::CannotStore if parent.is_some() => HeldReason::WaitsForHeld,
            other => other,
        };
        let row = self.insert(Some((reason, parent))).await?;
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

/// When it was made (research R10): the server's time for an attendant who waits. Else the
/// tablet's, moved and marked when it is later than now or earlier than the record before.
async fn made(phone: &Phone, sent: &Sent, attended: bool) -> laravel::Result<Made> {
    let mut made = Made::now();
    made.record = Some(RecordId {
        phone_id: phone.id,
        key: sent.key.clone(),
        seq: sent.seq,
        waited: !attended,
        accepted: None,
    });
    if !attended {
        let before = PhoneRecord::query()
            .filter(PhoneRecord::phone_id.eq(phone.id))
            .filter(PhoneRecord::seq.lt(sent.seq))
            .order_by(PhoneRecord::seq.desc())
            .first()
            .await?;
        let told = sent.made_ms.unwrap_or(made.arrived_ms);
        made.ms = before
            .map_or(told, |row| told.max(row.made_ms))
            .min(made.arrived_ms);
        made.certain = sent.time_certain && sent.made_ms == Some(made.ms);
    }
    Ok(made)
}

/// The sign-in the record names and its attendant: of this tablet, of the attendant it names, and
/// from before it was made (research R5).
async fn signed_by(
    phone: &Phone,
    sent: &Sent,
    made: &Made,
) -> laravel::Result<Option<(PhoneSignIn, User)>> {
    let Some(id) = sent.sign_in_id else {
        return Ok(None);
    };
    let sign_in = PhoneSignIn::find(id).await?.filter(|s| {
        s.phone_id == phone.id
            && Some(s.user_id) == sent.attendant
            && (s.from_ms <= made.ms || !made.certain)
    });
    let Some(sign_in) = sign_in else {
        return Ok(None);
    };
    let user = User::find_or_fail(sign_in.user_id).await?;
    Ok(Some((sign_in, user)))
}

/// The attendant of the shop that the record names.
async fn named_attendant(phone: &Phone, sent: &Sent) -> laravel::Result<Option<Uuid>> {
    let Some(id) = sent.attendant else {
        return Ok(None);
    };
    let user = User::find(id).await?;
    Ok(user
        .filter(|u| u.shop_id == Some(phone.shop_id))
        .map(|u| u.id))
}
