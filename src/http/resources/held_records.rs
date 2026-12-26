//! What a tablet sent that waits for the owner: what it says, why it waits, and the answer it got
//! (013 contracts/owner-web.md `held-records`).

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::MoneyResource;
use super::held_contents::{self, HeldContent, SaleRef};
use super::held_misfits::{WrongParts, WrongPrice};
use crate::models::{
    HeldDecision, HeldOutcome, HeldReason, Phone, PhoneRecord, RecordKind, Shop, User,
};
use crate::services::held_records;
use crate::support::Money;

/// How many decided records the list keeps below the waiting ones.
const DECIDED_SHOWN: usize = 50;

#[derive(Debug, Serialize)]
pub struct HeldDecisionInfo {
    pub outcome: HeldOutcome,
    pub reason: String,
    pub by: String,
    pub ts_ms: i64,
}

/// The held shift or sale that a record belongs to.
#[derive(Debug, Serialize)]
pub struct ParentRef {
    pub id: Uuid,
    pub kind: Option<RecordKind>,
}

#[derive(Debug, Serialize)]
pub struct HeldRecordRow {
    pub id: Uuid,
    pub kind: Option<RecordKind>,
    pub reason: Option<HeldReason>,
    /// None when it names nobody of this shop.
    pub attendant: Option<String>,
    pub device: String,
    pub made_ms: i64,
    pub time_certain: bool,
    pub arrived_ms: i64,
    /// None when the server cannot read it; then `raw` is what arrived.
    pub content: Option<HeldContent>,
    pub raw: Option<String>,
    /// The live sale that has its reference.
    pub clash: Option<SaleRef>,
    /// The first price in it that its item never had.
    pub wrong_price: Option<WrongPrice>,
    pub wrong_parts: Option<WrongParts>,
    pub belongs_to: Option<ParentRef>,
    /// How many undecided records belong to it.
    pub waiting: usize,
    pub decision: Option<HeldDecisionInfo>,
}

impl HeldRecordRow {
    /// The shop's undecided records in the order made, and the latest decided ones.
    pub async fn for_shop(shop: &Shop) -> laravel::Result<(Vec<Self>, Vec<Self>)> {
        let mut decided = Vec::new();
        let mut open = Vec::new();
        let mut parents = HashMap::new();
        for (record, decision) in held_records::of(shop.id).await? {
            let key = (record.phone_id, record.record_key.clone());
            parents.insert(key, (record.id, record.kind));
            match decision {
                Some(decision) => decided.push((record, decision)),
                None => open.push(record),
            }
        }
        decided.sort_by_key(|(_, d)| std::cmp::Reverse(d.ts_ms));
        decided.truncate(DECIDED_SHOWN);

        let users = open
            .iter()
            .chain(decided.iter().map(|(r, _)| r))
            .filter_map(|r| r.user_id)
            .chain(decided.iter().map(|(_, d)| d.decided_by));
        let names = User::names(users.collect::<Vec<_>>()).await?;
        let phones = open.iter().chain(decided.iter().map(|(r, _)| r));
        let devices = Phone::names(phones.map(|r| r.phone_id).collect::<Vec<_>>()).await?;

        let row = |record: &PhoneRecord, content: Option<HeldContent>| {
            let named = record.waits_for_key.clone();
            let parent = named.and_then(|key| parents.get(&(record.phone_id, key)));
            Self {
                id: record.id,
                kind: record.kind,
                reason: record.held_reason,
                attendant: record.user_id.and_then(|id| names.get(&id).cloned()),
                device: devices.get(&record.phone_id).cloned().unwrap_or_default(),
                made_ms: record.made_ms,
                time_certain: record.time_certain,
                arrived_ms: record.arrived_ms,
                raw: content.is_none().then(|| record.payload.clone()),
                content,
                clash: None,
                wrong_price: None,
                wrong_parts: None,
                belongs_to: parent.map(|&(id, kind)| ParentRef { id, kind }),
                waiting: 0,
                decision: None,
            }
        };
        let mut waiting_rows = Vec::with_capacity(open.len());
        for record in &open {
            let read = held_contents::read(shop, record).await?;
            waiting_rows.push(Self {
                waiting: held_records::waiting_on(record, &open).len(),
                clash: read.clash,
                wrong_price: read.wrong_price,
                wrong_parts: read.wrong_parts,
                ..row(record, read.content)
            });
        }
        let mut decided_rows = Vec::with_capacity(decided.len());
        for (record, decision) in &decided {
            let read = held_contents::read(shop, record).await?;
            decided_rows.push(Self {
                decision: Some(HeldDecisionInfo::new(decision, &names)),
                ..row(record, read.content)
            });
        }
        Ok((waiting_rows, decided_rows))
    }
}

impl HeldDecisionInfo {
    fn new(decision: &HeldDecision, names: &HashMap<Uuid, String>) -> Self {
        Self {
            outcome: decision.outcome,
            reason: decision.reason.clone(),
            by: names.get(&decision.decided_by).cloned().unwrap_or_default(),
            ts_ms: decision.ts_ms,
        }
    }
}

pub(super) fn money(minor: i64, shop: &Shop) -> MoneyResource {
    MoneyResource::new(Money(minor), &shop.currency)
}
