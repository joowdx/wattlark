//! When something was recorded (013 research R3). Online the two times are the same; a tablet that
//! was offline sends a record later, made at one time and arrived at another.

use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::models::{HeldReason, PhoneRecord};
use crate::support::now_ms;

#[derive(Clone, Debug)]
pub struct Made {
    /// When it was made, in the server's time.
    pub ms: i64,
    /// When the server got it; never before `ms`.
    pub arrived_ms: i64,
    /// False when the tablet could not tell the time it was made for sure.
    pub certain: bool,
    /// The tablet's record it came in; None for the web.
    pub record: Option<RecordId>,
}

/// How one record is named: the tablet, its key there, and its number in the order made.
#[derive(Clone, Debug)]
pub struct RecordId {
    pub phone_id: Uuid,
    pub key: String,
    pub seq: i64,
    /// The tablet kept it and sent it later; false when its attendant waited for the answer.
    pub waited: bool,
    /// The owner's word for it, when it was held.
    pub accepted: Option<Accepted>,
}

#[derive(Clone, Debug)]
pub struct Accepted {
    pub by: Uuid,
    pub reason: String,
    /// The checks the owner has decided, which are not made again.
    pub despite: Vec<HeldReason>,
}

/// More than a minute between making and arriving is late (research R11).
pub fn is_late(made_ms: i64, arrived_ms: i64) -> bool {
    const MINUTE_MS: i64 = 60_000;
    arrived_ms - made_ms > MINUTE_MS
}

impl Made {
    pub fn now() -> Self {
        Self::at(now_ms())
    }

    /// Made and arrived at `ms`.
    pub fn at(ms: i64) -> Self {
        Self {
            ms,
            arrived_ms: ms,
            certain: true,
            record: None,
        }
    }

    /// When the kept `record` was made, with the owner's word for it.
    pub fn of(record: &PhoneRecord, accepted: Option<Accepted>) -> Self {
        Self {
            ms: record.made_ms,
            arrived_ms: record.arrived_ms,
            certain: record.time_certain,
            record: Some(RecordId {
                phone_id: record.phone_id,
                key: record.record_key.clone(),
                seq: record.seq,
                waited: true,
                accepted,
            }),
        }
    }

    pub fn key(&self) -> Option<String> {
        self.record.as_ref().map(|r| r.key.clone())
    }

    /// Whether it happened without the server: what the shop changed since is no reason to refuse it.
    pub fn waited(&self) -> bool {
        self.record.as_ref().is_some_and(|r| r.waited)
    }

    /// Whether the owner accepted it although `reason` holds.
    pub fn accepted_despite(&self, reason: HeldReason) -> bool {
        self.accepted().is_some_and(|a| a.despite.contains(&reason))
    }

    /// Whose act the history names: the owner's when they accepted it, else that of who made it.
    pub fn actor(&self, made_by: Uuid) -> Uuid {
        self.accepted().map_or(made_by, |a| a.by)
    }

    pub(super) fn accepted(&self) -> Option<&Accepted> {
        self.record.as_ref()?.accepted.as_ref()
    }

    /// Adds the tablet's record to the data of the audit entry it caused.
    pub fn stamp(&self, data: &mut Value) {
        if let Some(record) = &self.record {
            data["record"] = json!({
                "phone_id": record.phone_id,
                "key": record.key,
                "seq": record.seq,
                "made_ms": self.ms,
                "arrived_ms": self.arrived_ms,
                "time_certain": self.certain,
            });
        }
    }
}
