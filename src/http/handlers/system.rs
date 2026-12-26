//! The System page (005 AS5-1 to AS5-3): storage and its estimate, the change-history check, and
//! the history itself, newest first, a page at a time; "Older" carries `before`, the
//! id of the oldest entry shown.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::http::resources::{HistoryRow, StorageSummary};
use crate::models::{AuditEntry, Shop, User};
use crate::services::storage::StorageMonitor;
use crate::services::{AuditGate, Clock};

const PAGE: u64 = 50;

/// `before` is text so that a bad value shows the newest page instead of an error.
#[laravel::query]
pub struct HistoryQuery {
    pub before: Option<String>,
}

pub async fn show(
    storage: Inject<StorageMonitor>,
    gate: Inject<AuditGate>,
    clock: Inject<dyn Clock>,
    Query(query): Query<HistoryQuery>,
) -> laravel::Result<Page> {
    let before = query
        .before
        .as_deref()
        .and_then(|raw| raw.trim().parse::<Uuid>().ok());
    let storage = StorageSummary::from(storage.estimate(clock.wall_ms()).await?);
    let shops = Shop::query()
        .order_by(Shop::created_ms)
        .order_by(Shop::name)
        .get()
        .await?;
    let entries = AuditEntry::page(PAGE, before).await?;
    let older_before = entries
        .last()
        .filter(|_| entries.len() as u64 == PAGE)
        .map(|last| last.id);
    let names = User::names(entries.iter().filter_map(|e| e.actor_user_id)).await?;
    let history = HistoryRow::list(entries, &shops, &names).await?;
    Ok(inertia::render(
        "System",
        props! {
            storage,
            audit_ok => gate.ok(),
            history,
            older_before,
            newest => before.is_some(),
        },
    ))
}
