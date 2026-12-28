//! Re-finding meters that changed address (001 research R4, US4). A poller whose meter has been
//! unreachable for [`REDISCOVER_AFTER_MS`], or whose address is answered by another device, asks
//! for a LAN scan. Scans run at most once per [`RESCAN_MS`] per shop and maker; pollers that ask
//! meanwhile wait for, and share, the latest result. A scan needs no sign-in (022 research R11).
//! A meter on a network that no broadcast reaches is looked for on that network too (022 FR-030).

use laravel::str::Uuid;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::services::Drivers;
use crate::services::clock::SharedClock;
use crate::services::meter_finder::{Found, MeterFinder};
use crate::support::Network;

/// A meter unreachable this long is looked for on the LAN.
pub const REDISCOVER_AFTER_MS: i64 = 30_000;
/// At most one scan per shop and maker in this period.
pub const RESCAN_MS: i64 = 60_000;
pub const SCAN_TIMEOUT: Duration = Duration::from_secs(5);

/// (shop id, name of the driver, the network searched beside the broadcast).
type Key = (Uuid, &'static str, Option<Network>);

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
    /// The latest scan of the shop's LAN for this maker, and of the network of `last_ip` when that
    /// is another one: a fresh one when the last is older
    /// than [`RESCAN_MS`], else the last result. Concurrent callers wait on one scan.
    pub async fn find(
        &self,
        clock: &SharedClock,
        shop: Uuid,
        drivers: &Drivers,
        finder: &dyn MeterFinder,
        last_ip: Option<&str>,
    ) -> Arc<Vec<Found>> {
        let far = last_ip.and_then(|ip| drivers.far_network(ip));
        let slot = self
            .slots
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .entry((shop, finder.driver(), far))
            .or_default()
            .clone();
        let mut slot = slot.lock().await;
        if let Some((at, found)) = &slot.last
            && clock.mono_ms() - at < RESCAN_MS
        {
            return found.clone();
        }
        let found = drivers.look_again(finder, far, SCAN_TIMEOUT).await;
        tracing::info!(shop = %shop, maker = finder.driver(), found = found.len(), "rediscovery scan");
        let found = Arc::new(found);
        slot.last = Some((clock.mono_ms(), found.clone()));
        found
    }
}
