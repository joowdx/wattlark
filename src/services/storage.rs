//! Storage estimate and low-space warning (001 FR-031): one open `storage_low` event per shop
//! while free space holds fewer than [`LOW_DAYS`] of readings. The latest estimate is kept for
//! the owner screens' banner (005 research R8).

use std::sync::{Arc, RwLock};

use laravel::db;
use laravel::model::create;
use serde::Serialize;

use crate::models::{Event, EventKind, Reading};

/// Where free disk space is read from.
pub trait FreeSpace: Send + Sync + 'static {
    fn free_bytes(&self) -> std::io::Result<u64>;
}

/// Bytes one stored reading takes, row and index together (estimate).
pub const READING_BYTES: u64 = 96;
/// Warn when free space holds fewer days of readings than this.
pub const LOW_DAYS: u64 = 7;
pub const STORAGE_CHECK_MS: i64 = 3_600_000;
const DAY_MS: i64 = 86_400_000;
/// The reading rate is measured over the last day, or at least this long.
const MIN_SPAN_MS: i64 = 3_600_000;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Storage {
    /// None when the free space cannot be read.
    pub free_bytes: Option<u64>,
    /// Measured: readings stored over the last day × [`READING_BYTES`].
    pub bytes_per_day: u64,
    pub days_left: Option<f64>,
    pub low: bool,
}

/// Checks storage and remembers the latest estimate.
#[derive(Clone)]
pub struct StorageMonitor {
    free: Arc<dyn FreeSpace>,
    latest: Arc<RwLock<Option<Storage>>>,
}

impl StorageMonitor {
    pub fn new(free: Arc<dyn FreeSpace>) -> Self {
        Self {
            free,
            latest: Default::default(),
        }
    }

    pub fn free_bytes(&self) -> std::io::Result<u64> {
        self.free.free_bytes()
    }

    pub fn latest(&self) -> Option<Storage> {
        *self.latest.read().unwrap_or_else(|e| e.into_inner())
    }

    pub async fn estimate(&self, now_ms: i64) -> laravel::Result<Storage> {
        let (n, first) = Reading::count_since(now_ms - DAY_MS).await?;
        let span = first.map_or(DAY_MS, |f| (now_ms - f).clamp(MIN_SPAN_MS, DAY_MS));
        let bytes_per_day = (n.max(0) as u64)
            .saturating_mul(READING_BYTES)
            .saturating_mul(DAY_MS as u64)
            / span as u64;
        let free_bytes = match self.free.free_bytes() {
            Ok(b) => Some(b),
            Err(e) => {
                tracing::warn!(error = %e, "cannot read free disk space");
                None
            }
        };
        let days_left = free_bytes
            .filter(|_| bytes_per_day > 0)
            .map(|f| f as f64 / bytes_per_day as f64);
        let low = free_bytes.is_some_and(|f| f < LOW_DAYS.saturating_mul(bytes_per_day));
        Ok(Storage {
            free_bytes,
            bytes_per_day,
            days_left,
            low,
        })
    }

    /// Estimates storage, opens a `storage_low` event for each shop without one while it is
    /// low, and closes them once it is not.
    pub async fn check(&self, now_ms: i64) -> laravel::Result<Storage> {
        let s = self.estimate(now_ms).await?;
        if s.low {
            let detail = format!(
                "{} MB free, about {:.1} days of readings left",
                s.free_bytes.unwrap_or(0) / 1_000_000,
                s.days_left.unwrap_or(0.0)
            );
            let shops = Event::shops_without_open(EventKind::StorageLow).await?;
            if !shops.is_empty() {
                tracing::warn!(%detail, "storage low");
                db::transaction(async |_| {
                    for shop_id in &shops {
                        create!(Event {
                            shop_id: *shop_id,
                            device_id: None,
                            machine_id: None,
                            kind: EventKind::StorageLow,
                            cause: None,
                            started_ms: now_ms,
                            ended_ms: None,
                            detail: detail.clone(),
                            actor_user_id: None,
                        })
                        .await?;
                    }
                    Ok(())
                })
                .await?;
            }
        } else if Event::close_open_of_kind(EventKind::StorageLow, now_ms).await? > 0 {
            tracing::info!("storage no longer low");
        }
        *self.latest.write().unwrap_or_else(|e| e.into_inner()) = Some(s);
        Ok(s)
    }
}
