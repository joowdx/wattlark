//! Which shops are scanning their network now (001 FR-011): one scan of a shop at a time.

use laravel::str::Uuid;
use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard};

#[derive(Clone, Default)]
pub struct Scans {
    running: Arc<Mutex<HashSet<Uuid>>>,
}

impl Scans {
    /// Marks the shop as scanning until the guard drops; None while another scan runs.
    pub fn begin(&self, shop: Uuid) -> Option<RunningScan> {
        lock(&self.running).insert(shop).then(|| RunningScan {
            running: self.running.clone(),
            shop,
        })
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
