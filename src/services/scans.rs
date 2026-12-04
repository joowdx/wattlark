//! The latest LAN scan of each shop, and which shops are scanning now (001 FR-011). Registering a
//! plug takes its model and address from the shop's latest scan; the Scan page shows it.

use laravel::str::Uuid;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard};

use crate::services::network_scanner::Found;
use crate::support::Mac;

/// One scan: when, with which account and vendor, of which address (none: the whole network).
#[derive(Debug, Clone)]
pub struct Scan {
    pub at_ms: i64,
    pub account_id: Uuid,
    pub vendor: String,
    pub target: Option<String>,
    pub found: Vec<Found>,
}

#[derive(Clone, Default)]
pub struct Scans {
    results: Arc<Mutex<HashMap<Uuid, Scan>>>,
    running: Arc<Mutex<HashSet<Uuid>>>,
}

impl Scans {
    /// The plug with this MAC in the shop's latest scan, if any.
    pub fn found(&self, shop: Uuid, mac: &Mac) -> Option<Found> {
        lock(&self.results)
            .get(&shop)?
            .found
            .iter()
            .find(|f| &f.mac == mac)
            .cloned()
    }

    /// Marks the shop as scanning until the guard drops; None while another scan runs.
    pub fn begin(&self, shop: Uuid) -> Option<RunningScan> {
        lock(&self.running).insert(shop).then(|| RunningScan {
            running: self.running.clone(),
            shop,
        })
    }

    pub fn latest(&self, shop: Uuid) -> Option<Scan> {
        lock(&self.results).get(&shop).cloned()
    }

    pub fn remember(&self, shop: Uuid, scan: Scan) {
        lock(&self.results).insert(shop, scan);
    }
}

pub struct RunningScan {
    running: Arc<Mutex<HashSet<Uuid>>>,
    shop: Uuid,
}

impl Drop for RunningScan {
    fn drop(&mut self) {
        lock(&self.running).remove(&self.shop);
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
