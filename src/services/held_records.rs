//! What waits for the owner's word: the held records with no decision (013 research R4).

use std::collections::HashSet;

use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{HeldDecision, PhoneRecord, RecordOutcome};

/// The shop's held records in the order made, with the decision on each that has one.
pub async fn of(shop: Uuid) -> laravel::Result<Vec<(PhoneRecord, Option<HeldDecision>)>> {
    let mut decisions: std::collections::HashMap<Uuid, HeldDecision> = HeldDecision::query()
        .filter(HeldDecision::shop_id.eq(shop))
        .get()
        .await?
        .into_iter()
        .map(|d| (d.record_id, d))
        .collect();
    let records = PhoneRecord::query()
        .filter(PhoneRecord::shop_id.eq(shop))
        .filter(PhoneRecord::outcome.eq(RecordOutcome::Held))
        .order_by(PhoneRecord::made_ms)
        .order_by(PhoneRecord::seq)
        .get()
        .await?;
    Ok(records
        .into_iter()
        .map(|r| {
            let decision = decisions.remove(&r.id);
            (r, decision)
        })
        .collect())
}

/// What the menu says of the shop's held records.
#[derive(Debug, Serialize)]
pub struct HeldCount {
    /// Those without a decision.
    pub waiting: usize,
    /// Whether there is or was one.
    pub ever: bool,
}

pub async fn count(shop: Uuid) -> laravel::Result<HeldCount> {
    let all = of(shop).await?;
    Ok(HeldCount {
        waiting: all.iter().filter(|(_, d)| d.is_none()).count(),
        ever: !all.is_empty(),
    })
}

pub async fn undecided(shop: Uuid) -> laravel::Result<Vec<PhoneRecord>> {
    let all = of(shop).await?.into_iter();
    Ok(all
        .filter_map(|(r, decision)| decision.is_none().then_some(r))
        .collect())
}

/// Those of `open`, undecided ones in the order made, that belong to `record`: a shift's sales and
/// its closing, and the voids of those sales.
pub fn waiting_on<'a>(record: &PhoneRecord, open: &'a [PhoneRecord]) -> Vec<&'a PhoneRecord> {
    let mut keys = HashSet::from([record.record_key.as_str()]);
    let mut waiting = Vec::new();
    for other in open.iter().filter(|r| r.phone_id == record.phone_id) {
        let belongs = other.waits_for_key.as_deref();
        if belongs.is_some_and(|key| keys.contains(key)) {
            keys.insert(&other.record_key);
            waiting.push(other);
        }
    }
    waiting
}
