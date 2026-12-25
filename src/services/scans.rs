//! What the latest LAN scan of each shop found, and which shops are scanning now (001 FR-011).
//! Registering a meter takes its model and address from there.

use laravel::str::Uuid;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard};

use crate::services::network_scanner::Found;
use crate::support::Mac;

#[derive(Clone, Default)]
pub struct Scans {
    found: Arc<Mutex<HashMap<Uuid, Vec<Found>>>>,
    running: Arc<Mutex<HashSet<Uuid>>>,
}

impl Scans {
    /// The meter with this MAC in the shop's latest scan, if any.
    pub fn found(&self, shop: Uuid, mac: &Mac) -> Option<Found> {
        lock(&self.found)
            .get(&shop)?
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

    pub fn remember(&self, shop: Uuid, found: Vec<Found>) {
        lock(&self.found).insert(shop, found);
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
