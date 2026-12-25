//! Daily deletion of customers' names (014 FR-020, 021 FR-018, data-model.md "Names to delete"): 30
//! days after their sale was settled. The sale and its order stay without it.

use laravel::str::Uuid;

use crate::models::{HeldName, PhoneRecord, SaleName};
use crate::services::settled::{self, KEPT_MS};

/// Deletes every name whose time is over; returns how many.
pub async fn run(now_ms: i64) -> laravel::Result<u64> {
    let over_ms = now_ms - KEPT_MS;
    Ok(of_sales(over_ms).await? + of_held_records(over_ms).await?)
}

async fn of_sales(over_ms: i64) -> laravel::Result<u64> {
    let named = SaleName::query().get().await?;
    let named: Vec<Uuid> = named.into_iter().map(|n| n.sale_id).collect();
    let settled = settled::since(&named).await?.into_iter();
    let over = settled
        .filter(|(_, ms)| *ms <= over_ms)
        .map(|(sale, _)| sale);
    SaleName::query()
        .filter(SaleName::sale_id.is_in(over))
        .delete()
        .await
}

/// The names of held records nobody decided about; a decision deletes the name itself.
async fn of_held_records(over_ms: i64) -> laravel::Result<u64> {
    let records = PhoneRecord::query().filter(PhoneRecord::arrived_ms.le(over_ms));
    let held = HeldName::query().get().await?;
    let over = records.filter(PhoneRecord::id.is_in(held.into_iter().map(|h| h.record_id)));
    let over = over.get().await?.into_iter().map(|r| r.id);
    HeldName::query()
        .filter(HeldName::record_id.is_in(over))
        .delete()
        .await
}
