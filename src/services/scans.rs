//! Which shops are scanning their network now (001 FR-011), and how far they are (022 FR-031): one
//! scan of a shop at a time.

use laravel::str::Uuid;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

use super::network_search::Progress;

type Running = Arc<Mutex<HashMap<Uuid, Progress>>>;

#[derive(Clone, Default)]
pub struct Scans {
    running: Running,
}

impl Scans {
    /// Marks the shop as scanning until the guard drops; None while another scan runs.
    pub fn begin(&self, shop: Uuid) -> Option<RunningScan> {
        let mut running = lock(&self.running);
        if running.contains_key(&shop) {
            return None;
        }
        running.insert(shop, Progress::default());
        Some(RunningScan {
            running: self.running.clone(),
            shop,
        })
    }

    /// How far the scan of `shop` is; None when none runs.
    pub fn progress(&self, shop: Uuid) -> Option<Progress> {
        lock(&self.running).get(&shop).cloned()
    }
}

pub struct RunningScan {
    running: Running,
    shop: Uuid,
}

impl RunningScan {
    pub fn is_at(&self, progress: Progress) {
        lock(&self.running).insert(self.shop, progress);
    }
}

impl Drop for RunningScan {
    fn drop(&mut self) {
        lock(&self.running).remove(&self.shop);
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
