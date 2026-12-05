//! Feeds each stored reading to the cycle detector of the machine the plug meters (spec 002).

use laravel::str::Uuid;

use super::poller::Poller;
use crate::services::cycles::Sample;
use crate::services::cycles::journal;

impl Poller {
    /// The detector for the plug's current machine, rebuilt from stored readings. A plug moved
    /// off a machine ends that machine's open cycle.
    pub(super) async fn follow_machine(&mut self, wall: i64) {
        let machine = self.conf.at.machine;
        if self.cycles.as_ref().map(|f| f.witness.machine_id) == machine {
            return;
        }
        if let Some(mut old) = self.cycles.take() {
            match old.plug_changed().await {
                Ok(starts) => self.announce(old.witness.machine_id, starts),
                Err(e) => {
                    tracing::warn!(plug = %self.conf.at.plug, error = %e, "cannot end the open cycle")
                }
            }
        }
        let Some(machine) = machine else { return };
        match journal::resume(machine, self.conf.at.plug, wall).await {
            Ok(f) => self.cycles = Some(f),
            Err(e) => {
                tracing::warn!(plug = %self.conf.at.plug, error = %e, "cannot start cycle detection")
            }
        }
    }

    pub(super) async fn detect(&mut self, ts_ms: i64, power_w: f64) {
        let Some(f) = self.cycles.as_mut() else {
            return;
        };
        let machine = f.witness.machine_id;
        match f.feed(Sample { ts_ms, power_w }).await {
            Ok(starts) => self.announce(machine, starts),
            Err(e) => {
                tracing::warn!(plug = %self.conf.at.plug, error = %e, "cannot store cycle outputs")
            }
        }
    }

    /// Tells the live screens about cycles that were just stored.
    fn announce(&self, machine: Uuid, starts: Vec<i64>) {
        for started_ms in starts {
            self.deps.live.cycle(self.conf.at.plug, machine, started_ms);
        }
    }
}
