//! Scripted network diagnosis: answers from a queue, then a default; records each call's meter
//! address.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard};

use async_trait::async_trait;

use crate::services::net_diag::{Diagnosis, NetDiag};

#[derive(Clone, Default)]
pub struct FakeNetDiag(Arc<Mutex<FakeDiagInner>>);

#[derive(Default)]
struct FakeDiagInner {
    script: VecDeque<Diagnosis>,
    default: Option<Diagnosis>,
    calls: Vec<Option<String>>,
}

impl FakeNetDiag {
    /// The next call answers `d`.
    pub fn push(&self, d: Diagnosis) {
        self.lock().script.push_back(d);
    }

    /// Calls with nothing queued answer `d` (initially: meter unreachable).
    pub fn set_default(&self, d: Diagnosis) {
        self.lock().default = Some(d);
    }

    pub fn calls(&self) -> Vec<Option<String>> {
        self.lock().calls.clone()
    }

    fn lock(&self) -> MutexGuard<'_, FakeDiagInner> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[async_trait]
impl NetDiag for FakeNetDiag {
    async fn diagnose(&self, meter_ip: Option<&str>) -> Diagnosis {
        let mut s = self.lock();
        s.calls.push(meter_ip.map(str::to_string));
        s.script.pop_front().unwrap_or_else(|| {
            s.default.clone().unwrap_or_else(|| {
                Diagnosis::MeterUnreachable("fake: router answered, meter did not".into())
            })
        })
    }
}
