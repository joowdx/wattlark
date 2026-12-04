use std::sync::Mutex;

use crate::services::storage::FreeSpace;

/// Free space set by the test; `None` makes reading it fail.
#[derive(Default)]
pub struct FakeFreeSpace(Mutex<Option<u64>>);

impl FakeFreeSpace {
    pub fn new(bytes: u64) -> Self {
        Self(Mutex::new(Some(bytes)))
    }

    pub fn set(&self, bytes: Option<u64>) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = bytes;
    }
}

impl FreeSpace for FakeFreeSpace {
    fn free_bytes(&self) -> std::io::Result<u64> {
        let v = *self.0.lock().unwrap_or_else(|e| e.into_inner());
        v.ok_or_else(|| std::io::Error::other("free space unavailable"))
    }
}
