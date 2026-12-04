//! The server's clocks, kept apart (001 research R7):
//! - `wall_ms`: epoch time, stored in rows; jumps when someone sets the clock.
//! - `mono_ms`: monotonic, stops while the host sleeps; thresholds and poll ticks use it.
//! - `boot_ms`: monotonic, runs on while the host sleeps; `boot − mono` growing means the host
//!   slept, `wall − boot` changing means the wall clock was set.
//!
//! `laravel::now()` gives wall time only, so the recorder takes this contract; tests drive
//! `support::fake::ManualClock`.

use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use futures::future::BoxFuture;

pub trait Clock: Send + Sync + 'static {
    fn wall_ms(&self) -> i64;
    fn mono_ms(&self) -> i64;
    fn boot_ms(&self) -> i64;
    /// Resolves once `mono_ms() >= target`.
    fn sleep_until(&self, mono_target_ms: i64) -> BoxFuture<'static, ()>;
}

pub type SharedClock = Arc<dyn Clock>;

/// The operating system's clocks.
pub struct SystemClock {
    start: Instant,
}

impl Default for SystemClock {
    fn default() -> Self {
        Self {
            start: Instant::now(),
        }
    }
}

impl Clock for SystemClock {
    fn wall_ms(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as i64)
    }

    /// `Instant` stops during sleep on macOS (`CLOCK_UPTIME_RAW`) and Linux (`CLOCK_MONOTONIC`).
    fn mono_ms(&self) -> i64 {
        self.start.elapsed().as_millis() as i64
    }

    fn boot_ms(&self) -> i64 {
        #[cfg(target_os = "linux")]
        let id = nix::time::ClockId::CLOCK_BOOTTIME;
        #[cfg(not(target_os = "linux"))]
        let id = nix::time::ClockId::CLOCK_MONOTONIC;
        nix::time::clock_gettime(id).map_or_else(
            |_| self.mono_ms(),
            |t| t.tv_sec() * 1000 + t.tv_nsec() / 1_000_000,
        )
    }

    fn sleep_until(&self, mono_target_ms: i64) -> BoxFuture<'static, ()> {
        let wait = (mono_target_ms - self.mono_ms()).max(0) as u64;
        Box::pin(tokio::time::sleep(Duration::from_millis(wait)))
    }
}

/// How long the host slept between two readings of the clocks.
pub fn slept_ms(mono_delta: i64, boot_delta: i64) -> i64 {
    boot_delta - mono_delta
}

/// How far the wall clock was moved between two readings, measured against boot time.
pub fn wall_jump_ms(wall_delta: i64, boot_delta: i64) -> i64 {
    wall_delta - boot_delta
}
