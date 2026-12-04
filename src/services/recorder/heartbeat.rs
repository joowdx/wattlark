//! Witnessing the server itself (001 research R7): the heartbeat task that keeps
//! `server_runs.heartbeat_ms` current and notices wall-clock jumps. The records it leaves are
//! written by [`crate::actions::server_runs`].

use laravel::str::Uuid;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use tokio::task::JoinHandle;

use crate::actions::server_runs;
use crate::models::ServerRun;
use crate::services::clock::{SharedClock, wall_jump_ms};

/// How often `server_runs.heartbeat_ms` is written.
pub const HEARTBEAT_MS: i64 = 5_000;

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

/// Startup: recovers from the last run and starts a new one. Runs before any poller starts.
pub async fn recover(clock: &SharedClock) -> laravel::Result<ServerRun> {
    server_runs::start(clock.wall_ms()).await
}

/// Starts the heartbeat task for `run`.
pub fn spawn(run: Uuid, clock: SharedClock, beat: Beat) -> JoinHandle<()> {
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

/// Writes the heartbeat; `jump` is how far the wall clock moved beyond the time that passed.
pub async fn heartbeat(run: Uuid, wall: i64, jump: i64) -> laravel::Result<()> {
    server_runs::beat(run, wall, jump).await
}
