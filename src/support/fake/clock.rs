use std::sync::{Arc, Mutex};

use futures::future::BoxFuture;
use tokio::sync::watch;

use crate::services::Clock;

#[derive(Debug, Clone, Copy)]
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
    /// Starts at `wall_ms` with mono = boot = 0.
    pub fn new(wall_ms: i64) -> Self {
        Self {
            times: Arc::new(Mutex::new(Times {
                wall: wall_ms,
                mono: 0,
                boot: 0,
            })),
            tx: Arc::new(watch::channel(0).0),
        }
    }

    /// Starts at the real wall time, so the store's own clock checks agree.
    pub fn now() -> Self {
        Self::new(crate::support::now_ms())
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

    fn get(&self) -> Times {
        *self.times.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl Clock for ManualClock {
    fn wall_ms(&self) -> i64 {
        self.get().wall
    }

    fn mono_ms(&self) -> i64 {
        self.get().mono
    }

    fn boot_ms(&self) -> i64 {
        self.get().boot
    }

    fn sleep_until(&self, mono_target_ms: i64) -> BoxFuture<'static, ()> {
        let mut rx = self.tx.subscribe();
        Box::pin(async move {
            let _ = rx.wait_for(|mono| *mono >= mono_target_ms).await;
        })
    }
}
