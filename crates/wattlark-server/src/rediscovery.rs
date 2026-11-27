//! Re-finding plugs that changed address (research.md R4, US4). A poller whose plug has been
//! unreachable for [`REDISCOVER_AFTER_MS`], or whose address is answered by another device, asks
//! for a LAN scan. Scans run at most once per [`RESCAN_MS`] per shop and vendor account (a scan
//! needs the account's credentials); pollers that ask meanwhile wait for, and share, the latest
//! result.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use wattlark_core::{AccountId, ShopId};
use wattlark_drivers::{Credentials, Discoverer, Found};

use crate::api::scan::BROADCAST;
use crate::time::SharedClock;

/// A plug unreachable this long is looked for on the LAN.
pub const REDISCOVER_AFTER_MS: i64 = 30_000;
/// At most one scan per shop and account in this period.
pub const RESCAN_MS: i64 = 60_000;
pub const SCAN_TIMEOUT: Duration = Duration::from_secs(5);

type Key = (ShopId, AccountId);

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
    /// The latest scan of the shop's LAN for this account: a fresh one when the last is older
    /// than [`RESCAN_MS`], else the last result. Concurrent callers wait on one scan.
    pub async fn find(
        &self,
        clock: &SharedClock,
        shop: ShopId,
        account: AccountId,
        discoverer: &dyn Discoverer,
        credentials: &Credentials,
    ) -> Arc<Vec<Found>> {
        let slot = self
            .slots
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .entry((shop, account))
            .or_default()
            .clone();
        let mut slot = slot.lock().await;
        if let Some((at, found)) = &slot.last
            && clock.mono_ms() - at < RESCAN_MS
        {
            return found.clone();
        }
        let found = match discoverer
            .discover(BROADCAST, credentials, SCAN_TIMEOUT)
            .await
        {
            Ok(f) => f,
            Err(e) => {
                tracing::warn!(shop = %shop, error = %e, "rediscovery scan failed");
                Vec::new()
            }
        };
        tracing::info!(shop = %shop, found = found.len(), "rediscovery scan");
        let found = Arc::new(found);
        slot.last = Some((clock.mono_ms(), found.clone()));
        found
    }
}
