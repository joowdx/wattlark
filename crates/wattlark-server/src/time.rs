//! Injectable clocks. Production reads the OS clocks; tests drive a [`ManualClock`].
//!
//! Three readings are kept apart (research.md R7):
//! - `wall_ms`: epoch time, stored in rows; can jump when someone sets the clock.
//! - `mono_ms`: monotonic, stops while the host sleeps; used for thresholds and poll ticks.
//! - `boot_ms`: monotonic, keeps running while the host sleeps; `boot − mono` growing means the
//!   host slept, `wall − boot` changing means the wall clock was set.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures::future::BoxFuture;
use tokio::sync::watch;

pub trait Clock: Send + Sync + 'static {
    fn wall_ms(&self) -> i64;
    fn mono_ms(&self) -> i64;
    fn boot_ms(&self) -> i64;
    /// Resolves once `mono_ms() >= target`.
    fn sleep_until(&self, mono_target_ms: i64) -> BoxFuture<'static, ()>;

    fn sleep(&self, ms: i64) -> BoxFuture<'static, ()> {
        self.sleep_until(self.mono_ms() + ms)
    }
}

pub type SharedClock = Arc<dyn Clock>;

/// The operating system's clocks.
pub struct SystemClock {
    start: std::time::Instant,
}

impl Default for SystemClock {
    fn default() -> Self {
        Self {
            start: std::time::Instant::now(),
        }
    }
}

impl SystemClock {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Clock for SystemClock {
    fn wall_ms(&self) -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as i64)
    }

    /// `Instant` stops during sleep on both macOS (`CLOCK_UPTIME_RAW`) and Linux
    /// (`CLOCK_MONOTONIC`).
    fn mono_ms(&self) -> i64 {
        self.start.elapsed().as_millis() as i64
    }

    fn boot_ms(&self) -> i64 {
        // Linux: CLOCK_BOOTTIME includes suspend. macOS: CLOCK_MONOTONIC includes sleep.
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Times {
    wall: i64,
    mono: i64,
    boot: i64,
}

/// A clock that only moves when the test says so. Clones share state.
#[derive(Clone)]
pub struct ManualClock {
    times: Arc<Mutex<Times>>,
    tx: Arc<watch::Sender<i64>>,
}

impl ManualClock {
    /// Starts at the given wall time with mono = boot = 0.
    pub fn new(wall_ms: i64) -> Self {
        let (tx, _) = watch::channel(0);
        Self {
            times: Arc::new(Mutex::new(Times {
                wall: wall_ms,
                mono: 0,
                boot: 0,
            })),
            tx: Arc::new(tx),
        }
    }

    /// Starts at the real current wall time (so database triggers that use the real clock agree).
    pub fn now() -> Self {
        Self::new(SystemClock::new().wall_ms())
    }

    fn update(&self, f: impl FnOnce(&mut Times)) {
        let mono = {
            let mut t = self.times.lock().unwrap_or_else(|e| e.into_inner());
            f(&mut t);
            t.mono
        };
        self.tx.send_replace(mono);
    }

    /// Normal passage of time: all three clocks move.
    pub fn advance(&self, ms: i64) {
        self.update(|t| {
            t.wall += ms;
            t.mono += ms;
            t.boot += ms;
        });
    }

    /// The host slept for `ms`: wall and boot move, mono does not.
    pub fn host_sleep(&self, ms: i64) {
        self.update(|t| {
            t.wall += ms;
            t.boot += ms;
        });
    }

    /// Someone set the wall clock by `delta_ms`.
    pub fn set_wall_by(&self, delta_ms: i64) {
        self.update(|t| t.wall += delta_ms);
    }
}

impl Clock for ManualClock {
    fn wall_ms(&self) -> i64 {
        self.times.lock().unwrap_or_else(|e| e.into_inner()).wall
    }

    fn mono_ms(&self) -> i64 {
        self.times.lock().unwrap_or_else(|e| e.into_inner()).mono
    }

    fn boot_ms(&self) -> i64 {
        self.times.lock().unwrap_or_else(|e| e.into_inner()).boot
    }

    fn sleep_until(&self, mono_target_ms: i64) -> BoxFuture<'static, ()> {
        let mut rx = self.tx.subscribe();
        Box::pin(async move {
            let _ = rx.wait_for(|mono| *mono >= mono_target_ms).await;
        })
    }
}
