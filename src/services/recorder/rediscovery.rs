//! Re-finding meters that changed address (001 research R4, US4). A poller whose meter has been
//! unreachable for [`REDISCOVER_AFTER_MS`], or whose address is answered by another device, asks
//! for a LAN scan. Scans run at most once per [`RESCAN_MS`] per shop and maker; pollers that ask
//! meanwhile wait for, and share, the latest result. A scan needs no sign-in (022 research R11).

use laravel::str::Uuid;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::services::clock::SharedClock;
use crate::services::meter_finder::{Found, MeterFinder};

/// A meter unreachable this long is looked for on the LAN.
pub const REDISCOVER_AFTER_MS: i64 = 30_000;
/// At most one scan per shop and maker in this period.
pub const RESCAN_MS: i64 = 60_000;
pub const SCAN_TIMEOUT: Duration = Duration::from_secs(5);

/// (shop id, name of the driver).
type Key = (Uuid, &'static str);

#[derive(Default)]
struct Slot {
    /// (mono ms when the scan finished, what it found).
    last: Option<(i64, Arc<Vec<Found>>)>,
}

#[derive(Clone, Default)]
pub struct Rediscovery {
    slots: Arc<Mutex<HashMap<Key, Arc<tokio::sync::Mutex<Slot>>>>>,
}

impl Rediscovery {
    /// The latest scan of the shop's LAN for this maker: a fresh one when the last is older
    /// than [`RESCAN_MS`], else the last result. Concurrent callers wait on one scan.
    pub async fn find(
        &self,
        clock: &SharedClock,
        shop: Uuid,
        finder: &dyn MeterFinder,
    ) -> Arc<Vec<Found>> {
        let slot = self
            .slots
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .entry((shop, finder.driver()))
            .or_default()
            .clone();
        let mut slot = slot.lock().await;
        if let Some((at, found)) = &slot.last
            && clock.mono_ms() - at < RESCAN_MS
        {
            return found.clone();
        }
        let found = finder.scan(SCAN_TIMEOUT).await;
        tracing::info!(shop = %shop, maker = finder.driver(), found = found.len(), "rediscovery scan");
        let found = Arc::new(found);
        slot.last = Some((clock.mono_ms(), found.clone()));
        found
    }
}
