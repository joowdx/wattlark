//! The System page (005 AS5-1 to AS5-3): storage and its estimate, the change-history check, and
//! the history itself, newest first, a page at a time; "Older" carries `before_seq`.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::resources::{HistoryRow, StorageSummary};
use crate::models::{AuditEntry, Shop, User};
use crate::services::storage::StorageMonitor;
use crate::services::{AuditGate, Clock};

const PAGE: u64 = 50;

/// `before_seq` is text so that a bad value shows the newest page instead of an error.
#[laravel::query]
pub struct HistoryQuery {
    pub before_seq: Option<String>,
}

pub async fn show(
    Authenticated(me): Authenticated<User>,
    storage: Inject<StorageMonitor>,
    gate: Inject<AuditGate>,
    clock: Inject<dyn Clock>,
    Query(query): Query<HistoryQuery>,
) -> laravel::Result<Page> {
    let before = query.before_seq.as_deref().and_then(positive);
    let storage = StorageSummary::from(storage.estimate(clock.wall_ms()).await?);
    let shops = Shop::query().order_by(Shop::id).get().await?;
    let entries = AuditEntry::page(PAGE, before).await?;
    let older_before_seq = entries
        .last()
        .filter(|last| entries.len() as u64 == PAGE && last.seq > 1)
        .map(|last| last.seq);
    let history = HistoryRow::list(entries, &shops, &me);
    Ok(inertia::render(
        "System",
        props! {
            storage,
            audit_ok => gate.ok(),
            history,
            older_before_seq,
            newest => before.is_some(),
        },
    ))
}

fn positive(raw: &str) -> Option<i64> {
    raw.trim().parse::<i64>().ok().filter(|seq| *seq > 0)
}
