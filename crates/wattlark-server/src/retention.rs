//! Daily retention (FR-020): raw readings older than [`RAW_KEPT_MS`] are replaced by minute
//! summaries, which are kept forever. Runs at startup and then once a day.

use std::collections::BTreeMap;

use tokio::task::JoinHandle;
use wattlark_core::Reading;
use wattlark_core::reading::{MINUTE_MS, MinuteSummary};

use crate::api::readings::RAW_KEPT_MS;
use crate::store::Store;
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
