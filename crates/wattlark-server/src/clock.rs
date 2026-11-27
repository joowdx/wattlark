//! Witnessing the server itself (research.md R7): a heartbeat row in `server_runs`, startup
//! `server_stopped` gaps, host-sleep detection and `clock_adjusted` events.

use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use sqlx::SqliteConnection;
use tokio::task::JoinHandle;
use wattlark_core::witness::{EventKind, GapCause};
use wattlark_core::{DeviceId, MachineId, ShopId};

use crate::store::Store;
use crate::store::events::{self, NewEvent};
use crate::time::SharedClock;

/// How often `server_runs.heartbeat_ms` is written.
pub const HEARTBEAT_MS: i64 = 5_000;
/// A stop or host sleep shorter than this is not a gap (a quick restart).
pub const STOPPED_MIN_MS: i64 = 10_000;
/// A wall-clock change larger than this (either way) is recorded as `clock_adjusted`.
pub const CLOCK_JUMP_MS: i64 = 60_000;

/// How long the host slept between two readings of the clocks: boot time keeps running during
/// sleep, monotonic time does not.
pub fn slept_ms(mono_delta: i64, boot_delta: i64) -> i64 {
    boot_delta - mono_delta
}

/// How far the wall clock was moved between two readings, measured against boot time.
pub fn wall_jump_ms(wall_delta: i64, boot_delta: i64) -> i64 {
    wall_delta - boot_delta
}

/// When the heartbeat task next runs (mono ms); tests wait for it to move past "now".
#[derive(Clone, Default)]
pub struct Beat(Arc<AtomicI64>);

impl Beat {
    pub fn next_due_mono(&self) -> i64 {
        self.0.load(Ordering::Acquire)
    }

    fn set(&self, mono: i64) {
        self.0.store(mono, Ordering::Release);
    }
}

/// This server run, created by [`recover`].
pub struct Run {
    id: i64,
}

/// Startup: closes events a stopped server left open at its last heartbeat, gives every enabled
/// device a `server_stopped` gap when the stop lasted [`STOPPED_MIN_MS`] or more, and starts a
/// new `server_runs` row. Runs before any poller starts.
pub async fn recover(store: &Store, clock: &SharedClock) -> sqlx::Result<Run> {
    let now = clock.wall_ms();
    let mut tx = store.begin().await?;
    let prev: Option<i64> =
        sqlx::query_scalar("SELECT heartbeat_ms FROM server_runs ORDER BY id DESC LIMIT 1")
            .fetch_optional(&mut *tx)
            .await?;
    if let Some(beat) = prev {
        let had_gap =
            events::close_all_open(&mut tx, beat, "closed when the server stopped").await?;
        if now - beat >= STOPPED_MIN_MS {
            stopped_gaps(&mut tx, beat, now, &had_gap).await?;
        }
    }
    let id = sqlx::query_scalar(
        "INSERT INTO server_runs (started_ms, heartbeat_ms, version) VALUES (?, ?, ?) RETURNING id",
    )
    .bind(now)
    .bind(now)
    .bind(env!("CARGO_PKG_VERSION"))
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Run { id })
}

async fn stopped_gaps(
    conn: &mut SqliteConnection,
    beat: i64,
    now: i64,
    had_gap: &[DeviceId],
) -> sqlx::Result<()> {
    let rows: Vec<(i64, i64, Option<i64>, Option<i64>)> = sqlx::query_as(
        "SELECT d.id, d.shop_id, md.machine_id,
                (SELECT max(ts_ms) FROM readings r WHERE r.device_id = d.id)
         FROM devices d
         LEFT JOIN machine_devices md ON md.device_id = d.id AND md.to_ms IS NULL
         WHERE d.enabled = 1 ORDER BY d.id",
    )
    .fetch_all(&mut *conn)
    .await?;
    for (device, shop, machine, last) in rows {
        let device = DeviceId(device);
        // A device already in a gap was last witnessed when that gap was closed (the heartbeat).
        let started = if had_gap.contains(&device) {
            beat
        } else {
            last.unwrap_or(beat)
        };
        let started = started.min(now);
        let mut e = NewEvent::device(
            ShopId(shop),
            device,
            machine.map(MachineId),
            EventKind::Gap,
            Some(GapCause::ServerStopped),
            started,
        );
        e.ended_ms = Some(now);
        e.detail = format!(
            "server was not running for {} s",
            (now - beat).max(0) / 1000
        );
        events::insert(conn, &e).await?;
    }
    Ok(())
}

impl Run {
    /// Starts the heartbeat task.
    pub fn spawn_heartbeat(&self, store: Store, clock: SharedClock, beat: Beat) -> JoinHandle<()> {
        let id = self.id;
        let mut prev = (clock.wall_ms(), clock.boot_ms());
        let mut next = clock.mono_ms() + HEARTBEAT_MS;
        beat.set(next);
        tokio::spawn(async move {
            loop {
                clock.sleep_until(next).await;
                let now = (clock.wall_ms(), clock.boot_ms());
                let jump = wall_jump_ms(now.0 - prev.0, now.1 - prev.1);
                if let Err(e) = heartbeat(&store, id, now.0, jump).await {
                    tracing::warn!(error = %e, "heartbeat not written");
                }
                prev = now;
                let mono = clock.mono_ms();
                next = if next + HEARTBEAT_MS >= mono {
                    next + HEARTBEAT_MS
                } else {
                    mono + HEARTBEAT_MS
                };
                beat.set(next);
            }
        })
    }

    /// The last heartbeat, written at shutdown so the next start knows when this run ended.
    pub async fn finish(&self, store: &Store, clock: &SharedClock) {
        if let Err(e) = heartbeat(store, self.id, clock.wall_ms(), 0).await {
            tracing::warn!(error = %e, "final heartbeat not written");
        }
    }
}

async fn heartbeat(store: &Store, run: i64, wall: i64, jump: i64) -> sqlx::Result<()> {
    let mut tx = store.begin().await?;
    sqlx::query("UPDATE server_runs SET heartbeat_ms = ? WHERE id = ?")
        .bind(wall)
        .bind(run)
        .execute(&mut *tx)
        .await?;
    if jump.abs() > CLOCK_JUMP_MS {
        tracing::warn!(jump_ms = jump, "wall clock changed");
        let shops: Vec<i64> = sqlx::query_scalar("SELECT id FROM shops ORDER BY id")
            .fetch_all(&mut *tx)
            .await?;
        for shop in shops {
            let e = NewEvent {
                shop_id: ShopId(shop),
                device_id: None,
                machine_id: None,
                kind: EventKind::ClockAdjusted.as_str(),
                cause: None,
                started_ms: wall,
                ended_ms: Some(wall),
                detail: format!("wall clock moved by {:+} s", jump / 1000),
                actor_user_id: None,
            };
            events::insert(&mut tx, &e).await?;
        }
    }
    tx.commit().await
}
