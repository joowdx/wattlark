//! Witnessing the server itself (001 research R7): a heartbeat in `server_runs`, `server_stopped`
//! gaps at startup and `clock_adjusted` events.

use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use laravel::model::create;
use tokio::task::JoinHandle;

use super::conf::STOPPED_MIN_MS;
use crate::models::{Assignment, Event, EventKind, GapCause, Plug, Reading, ServerRun, Shop};
use crate::services::clock::{SharedClock, wall_jump_ms};

/// How often `server_runs.heartbeat_ms` is written.
pub const HEARTBEAT_MS: i64 = 5_000;
/// A wall-clock change larger than this (either way) is recorded as `clock_adjusted`.
pub const CLOCK_JUMP_MS: i64 = 60_000;

/// When the heartbeat next runs (mono ms); tests wait for it to move past "now".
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

/// Startup: closes events a stopped server left open at its last heartbeat, gives every enabled
/// plug a `server_stopped` gap when the stop lasted [`STOPPED_MIN_MS`] or more, and starts a new
/// run. Runs before any poller starts.
pub async fn recover(clock: &SharedClock) -> laravel::Result<ServerRun> {
    let now = clock.wall_ms();
    laravel::db::transaction(async |_| {
        if let Some(beat) = ServerRun::last_heartbeat().await? {
            let in_gap = Event::close_all_open(beat, "closed when the server stopped").await?;
            if now - beat >= STOPPED_MIN_MS {
                stopped_gaps(beat, now, &in_gap).await?;
            }
        }
        ServerRun::start(now).await
    })
    .await
}

async fn stopped_gaps(beat: i64, now: i64, in_gap: &[i64]) -> laravel::Result<()> {
    let plugs = Plug::query()
        .filter(Plug::enabled.eq(true))
        .order_by(Plug::id)
        .get()
        .await?;
    for plug in plugs {
        let machine = Assignment::query()
            .filter(Assignment::device_id.eq(plug.id))
            .filter(Assignment::to_ms.is_null())
            .first()
            .await?
            .map(|a| a.machine_id);
        // A plug already in a gap was last witnessed when that gap was closed (the heartbeat).
        let last = Reading::latest(plug.id).await?.map(|r| r.ts_ms);
        let started = if in_gap.contains(&plug.id) {
            beat
        } else {
            last.unwrap_or(beat)
        };
        create!(Event {
            shop_id: plug.shop_id,
            device_id: Some(plug.id),
            machine_id: machine,
            kind: EventKind::Gap,
            cause: Some(GapCause::ServerStopped),
            started_ms: started.min(now),
            ended_ms: Some(now),
            detail: format!(
                "server was not running for {} s",
                (now - beat).max(0) / 1000
            ),
            actor_user_id: None,
        })
        .await?;
    }
    Ok(())
}

/// Starts the heartbeat task for `run`.
pub fn spawn(run: i64, clock: SharedClock, beat: Beat) -> JoinHandle<()> {
    let mut prev = (clock.wall_ms(), clock.boot_ms());
    let mut next = clock.mono_ms() + HEARTBEAT_MS;
    beat.set(next);
    laravel::task::spawn(async move {
        loop {
            clock.sleep_until(next).await;
            let now = (clock.wall_ms(), clock.boot_ms());
            let jump = wall_jump_ms(now.0 - prev.0, now.1 - prev.1);
            if let Err(e) = heartbeat(run, now.0, jump).await {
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

/// Writes the heartbeat and, after a wall-clock jump, a `clock_adjusted` event for every shop.
pub async fn heartbeat(run: i64, wall: i64, jump: i64) -> laravel::Result<()> {
    laravel::db::transaction(async |_| {
        ServerRun::beat(run, wall).await?;
        if jump.abs() <= CLOCK_JUMP_MS {
            return Ok(());
        }
        tracing::warn!(jump_ms = jump, "wall clock changed");
        for shop in Shop::query().order_by(Shop::id).get().await? {
            create!(Event {
                shop_id: shop.id,
                device_id: None,
                machine_id: None,
                kind: EventKind::ClockAdjusted,
                cause: None,
                started_ms: wall,
                ended_ms: Some(wall),
                detail: format!("wall clock moved by {:+} s", jump / 1000),
                actor_user_id: None,
            })
            .await?;
        }
        Ok(())
    })
    .await
}
