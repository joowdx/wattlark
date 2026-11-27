//! Daily retention (FR-020): raw readings older than [`RAW_KEPT_MS`] are replaced by minute
//! summaries, which are kept forever. Runs at startup and then once a day. Also the storage
//! estimate and low-space warning (FR-031).

use std::collections::BTreeMap;

use tokio::task::JoinHandle;
use wattlark_core::reading::{MINUTE_MS, MinuteSummary};
use wattlark_core::witness::EventKind;
use wattlark_core::{Reading, ShopId};

use crate::api::readings::RAW_KEPT_MS;
use crate::store::Store;
use crate::store::events::{self, NewEvent};
use crate::time::SharedClock;

pub const RETENTION_EVERY_MS: i64 = 86_400_000;
/// Readings handled per write transaction, so the reading writer is never held up for long.
const CHUNK_MS: i64 = 3_600_000;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Report {
    /// Minute summaries written.
    pub minutes: u64,
    /// Raw readings deleted.
    pub deleted: u64,
}

#[derive(sqlx::FromRow)]
struct Row {
    ts_ms: i64,
    shop_id: i64,
    machine_id: Option<i64>,
    power_w: f64,
    voltage_v: Option<f64>,
    current_a: Option<f64>,
    relay_on: bool,
}

impl Row {
    fn reading(&self) -> Reading {
        Reading {
            ts_ms: self.ts_ms,
            power_w: self.power_w,
            voltage_v: self.voltage_v,
            current_a: self.current_a,
            relay_on: self.relay_on,
            on_time_s: None,
        }
    }
}

const COLS: &str = "ts_ms, shop_id, machine_id, power_w, voltage_v, current_a, relay_on";

/// Summarises and deletes every raw reading in a minute that ended more than a year before
/// `now_ms`.
pub async fn run_once(store: &Store, now_ms: i64) -> sqlx::Result<Report> {
    let cutoff = MinuteSummary::minute_of(now_ms - RAW_KEPT_MS);
    let devices: Vec<i64> =
        sqlx::query_scalar("SELECT DISTINCT device_id FROM readings WHERE ts_ms < ?")
            .bind(cutoff)
            .fetch_all(store.reader())
            .await?;
    let mut report = Report::default();
    for device in devices {
        loop {
            let first: Option<i64> = sqlx::query_scalar(
                "SELECT min(ts_ms) FROM readings WHERE device_id = ? AND ts_ms < ?",
            )
            .bind(device)
            .bind(cutoff)
            .fetch_one(store.reader())
            .await?;
            let Some(first) = first else { break };
            let from = MinuteSummary::minute_of(first);
            let to = (from + CHUNK_MS).min(cutoff);
            let r = chunk(store, device, from, to).await?;
            report.minutes += r.minutes;
            report.deleted += r.deleted;
        }
    }
    Ok(report)
}

/// One device's readings in [from, to), both minute boundaries.
async fn chunk(store: &Store, device: i64, from: i64, to: i64) -> sqlx::Result<Report> {
    let pool = store.reader();
    let rows: Vec<Row> = sqlx::query_as(&format!(
        "SELECT {COLS} FROM readings WHERE device_id = ? AND ts_ms >= ? AND ts_ms < ?
         ORDER BY ts_ms"
    ))
    .bind(device)
    .bind(from)
    .bind(to)
    .fetch_all(pool)
    .await?;
    let prev: Option<Row> = sqlx::query_as(&format!(
        "SELECT {COLS} FROM readings WHERE device_id = ? AND ts_ms < ? ORDER BY ts_ms DESC LIMIT 1"
    ))
    .bind(device)
    .bind(from)
    .fetch_optional(pool)
    .await?;
    let next: Option<Row> = sqlx::query_as(&format!(
        "SELECT {COLS} FROM readings WHERE device_id = ? AND ts_ms >= ? ORDER BY ts_ms LIMIT 1"
    ))
    .bind(device)
    .bind(to)
    .fetch_optional(pool)
    .await?;

    let mut minutes: BTreeMap<i64, Vec<&Row>> = BTreeMap::new();
    for r in &rows {
        minutes
            .entry(MinuteSummary::minute_of(r.ts_ms))
            .or_default()
            .push(r);
    }
    let groups: Vec<(i64, Vec<&Row>)> = minutes.into_iter().collect();
    let mut tx = store.begin().await?;
    let mut report = Report::default();
    for (i, (minute, group)) in groups.iter().enumerate() {
        let readings: Vec<Reading> = group.iter().map(|r| r.reading()).collect();
        let before = match i {
            0 => prev.as_ref().map(Row::reading),
            _ => groups[i - 1].1.last().map(|r| r.reading()),
        };
        let after = match groups.get(i + 1) {
            Some((_, g)) => g.first().map(|r| r.reading()),
            None => next.as_ref().map(Row::reading),
        };
        let Some(s) = MinuteSummary::summarise(*minute, before.as_ref(), &readings, after.as_ref())
        else {
            continue;
        };
        debug_assert_eq!(s.minute_ms % MINUTE_MS, 0);
        let head = group[0];
        let done = sqlx::query(
            "INSERT OR IGNORE INTO readings_minute (device_id, minute_ms, shop_id, machine_id,
                 samples, power_avg_w, power_min_w, power_max_w, voltage_avg_v, current_avg_a,
                 energy_wh, relay_off_any)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(device)
        .bind(s.minute_ms)
        .bind(head.shop_id)
        .bind(head.machine_id)
        .bind(s.samples)
        .bind(s.power_avg_w)
        .bind(s.power_min_w)
        .bind(s.power_max_w)
        .bind(s.voltage_avg_v)
        .bind(s.current_avg_a)
        .bind(s.energy_wh)
        .bind(s.relay_off_any)
        .execute(&mut *tx)
        .await?;
        report.minutes += done.rows_affected();
    }
    report.deleted =
        sqlx::query("DELETE FROM readings WHERE device_id = ? AND ts_ms >= ? AND ts_ms < ?")
            .bind(device)
            .bind(from)
            .bind(to)
            .execute(&mut *tx)
            .await?
            .rows_affected();
    tx.commit().await?;
    Ok(report)
}

/// Runs retention now and then every [`RETENTION_EVERY_MS`].
pub fn spawn(store: Store, clock: SharedClock) -> JoinHandle<()> {
    tokio::spawn(async move {
        loop {
            match run_once(&store, clock.wall_ms()).await {
                Ok(r) if r.deleted > 0 => {
                    tracing::info!(minutes = r.minutes, deleted = r.deleted, "retention")
                }
                Ok(_) => {}
                Err(e) => tracing::warn!(error = %e, "retention failed"),
            }
            clock.sleep(RETENTION_EVERY_MS).await;
        }
    })
}

// ---- Storage estimate and warning (FR-031) ----

/// Where free disk space is read from; a trait so tests can fake it.
pub trait FreeSpace: Send + Sync + 'static {
    fn free_bytes(&self) -> std::io::Result<u64>;
}

/// Free space on the file system holding `path`, for unprivileged writes.
pub struct DiskFreeSpace(pub std::path::PathBuf);

impl FreeSpace for DiskFreeSpace {
    fn free_bytes(&self) -> std::io::Result<u64> {
        let s = nix::sys::statvfs::statvfs(&self.0)?;
        #[allow(clippy::useless_conversion)] // the field types differ between platforms
        Ok(u64::from(s.blocks_available()).saturating_mul(u64::from(s.fragment_size())))
    }
}

/// Bytes one stored reading takes, row and index together (estimate).
pub const READING_BYTES: u64 = 96;
/// Warn when free space holds fewer days of readings than this.
pub const LOW_DAYS: u64 = 7;
pub const STORAGE_CHECK_MS: i64 = 3_600_000;
const DAY_MS: i64 = 86_400_000;
/// The reading rate is measured over the last day, or at least this long.
const MIN_SPAN_MS: i64 = 3_600_000;

#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
pub struct Storage {
    /// None when the free space cannot be read.
    pub free_bytes: Option<u64>,
    /// Measured: readings stored over the last day × [`READING_BYTES`].
    pub bytes_per_day: u64,
    pub days_left: Option<f64>,
    pub low: bool,
}

pub async fn estimate(store: &Store, free: &dyn FreeSpace, now_ms: i64) -> sqlx::Result<Storage> {
    let (n, first): (i64, Option<i64>) = sqlx::query_as(
        "SELECT count(*), min(r.ts_ms) FROM devices d
         JOIN readings r ON r.device_id = d.id AND r.ts_ms >= ?",
    )
    .bind(now_ms - DAY_MS)
    .fetch_one(store.reader())
    .await?;
    let span = first.map_or(DAY_MS, |f| (now_ms - f).clamp(MIN_SPAN_MS, DAY_MS));
    let bytes_per_day = (n.max(0) as u64)
        .saturating_mul(READING_BYTES)
        .saturating_mul(DAY_MS as u64)
        / span as u64;
    let free_bytes = match free.free_bytes() {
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

/// Estimates storage and keeps one open `storage_low` event per shop (device_id NULL) while it
/// is low; closes them once it is not.
pub async fn check(store: &Store, free: &dyn FreeSpace, now_ms: i64) -> sqlx::Result<Storage> {
    let s = estimate(store, free, now_ms).await?;
    if s.low {
        let shops: Vec<i64> = sqlx::query_scalar(
            "SELECT id FROM shops s WHERE NOT EXISTS (
                 SELECT 1 FROM events e
                 WHERE e.shop_id = s.id AND e.kind = 'storage_low' AND e.ended_ms IS NULL)",
        )
        .fetch_all(store.reader())
        .await?;
        if !shops.is_empty() {
            let detail = format!(
                "{} MB free, about {:.1} days of readings left",
                s.free_bytes.unwrap_or(0) / 1_000_000,
                s.days_left.unwrap_or(0.0)
            );
            tracing::warn!(%detail, "storage low");
            let mut tx = store.begin().await?;
            for shop in shops {
                let e = NewEvent {
                    shop_id: ShopId(shop),
                    device_id: None,
                    machine_id: None,
                    kind: EventKind::StorageLow.as_str(),
                    cause: None,
                    started_ms: now_ms,
                    ended_ms: None,
                    detail: detail.clone(),
                    actor_user_id: None,
                };
                events::insert(&mut tx, &e).await?;
            }
            tx.commit().await?;
        }
    } else {
        let open: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM events WHERE kind = 'storage_low' AND ended_ms IS NULL",
        )
        .fetch_one(store.reader())
        .await?;
        if open > 0 {
            sqlx::query(
                "UPDATE events SET ended_ms = ? WHERE kind = 'storage_low' AND ended_ms IS NULL",
            )
            .bind(now_ms)
            .execute(store.writer())
            .await?;
            tracing::info!("storage no longer low");
        }
    }
    Ok(s)
}

/// Checks storage now and then every [`STORAGE_CHECK_MS`].
/// The latest storage estimate, read by the owner screens' banners (005 research R8).
pub type StorageCache = std::sync::Arc<std::sync::RwLock<Option<Storage>>>;

pub fn remember(cache: &StorageCache, s: Storage) {
    *cache.write().unwrap_or_else(|e| e.into_inner()) = Some(s);
}

pub fn spawn_storage_watch(
    store: Store,
    clock: SharedClock,
    free: std::sync::Arc<dyn FreeSpace>,
    cache: StorageCache,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        loop {
            match check(&store, free.as_ref(), clock.wall_ms()).await {
                Ok(s) => remember(&cache, s),
                Err(e) => tracing::warn!(error = %e, "storage check failed"),
            }
            clock.sleep(STORAGE_CHECK_MS).await;
        }
    })
}
