//! Feeds each stored reading to the cycle detector of the machine on its channel (spec 002).

use laravel::str::Uuid;

use super::channels::{Channel, On};
use crate::models::ApplianceProfile;
use crate::services::cycles::Sample;
use crate::services::cycles::journal;

impl Channel {
    /// The detector for the channel's current machine, rebuilt from stored readings. A channel moved
    /// off a machine ends that machine's open cycle.
    pub(super) async fn follow_machine(&mut self, on: On<'_>, wall: i64) {
        let machine = self.conf.machine;
        if self.cycles.as_ref().map(|f| f.witness.machine_id) == machine {
            self.follow_profile(on, wall).await;
            return;
        }
        if let Some(mut old) = self.cycles.take() {
            match old.meter_changed().await {
                Ok(starts) => self.announce(on, old.witness.machine_id, starts).await,
                Err(e) => {
                    tracing::warn!(channel = %self.conf.id, error = %e, "cannot end the open cycle")
                }
            }
        }
        let Some(machine) = machine else { return };
        if let Err(e) = on.deps.live.load_cycles(machine).await {
            tracing::warn!(%machine, error = %e, "cannot read the machine's cycles");
        }
        match journal::resume(machine, self.conf.id, wall).await {
            Ok((f, starts)) => {
                self.cycles = Some(f);
                self.announce(on, machine, starts).await;
            }
            Err(e) => {
                tracing::warn!(channel = %self.conf.id, error = %e, "cannot start cycle detection")
            }
        }
    }

    /// A changed profile takes over now, or after the open cycle (US5-AS3).
    async fn follow_profile(&mut self, on: On<'_>, wall: i64) {
        let (Some(f), Some(id)) = (self.cycles.as_mut(), self.conf.profile) else {
            return;
        };
        if f.profile_id() == id {
            return;
        }
        let machine = f.witness.machine_id;
        let changed = match ApplianceProfile::find_by_id(id).await {
            Ok(Some(p)) => f.change_profile(&p, wall).await,
            Ok(None) => Err(laravel::Error::msg("the machine's profile is not stored")),
            Err(e) => Err(e),
        };
        match changed {
            Ok(starts) => self.announce(on, machine, starts).await,
            Err(e) => {
                tracing::warn!(channel = %self.conf.id, error = %e, "cannot change the profile")
            }
        }
    }

    pub(super) async fn detect(&mut self, on: On<'_>, ts_ms: i64, power_w: f64) {
        let Some(f) = self.cycles.as_mut() else {
            return;
        };
        let machine = f.witness.machine_id;
        match f.feed(Sample { ts_ms, power_w }).await {
            Ok(starts) => self.announce(on, machine, starts).await,
            Err(e) => {
                tracing::warn!(channel = %self.conf.id, error = %e, "cannot store cycle outputs")
            }
        }
    }

    /// The meter did not answer: a cycle silent for its abandon wait ends in the gap (US3-AS8).
    pub(super) async fn quiet(&mut self, on: On<'_>, wall: i64) {
        let Some(f) = self.cycles.as_mut() else {
            return;
        };
        let machine = f.witness.machine_id;
        match f.quiet_until(wall).await {
            Ok(starts) => self.announce(on, machine, starts).await,
            Err(e) => {
                tracing::warn!(channel = %self.conf.id, error = %e, "cannot end the silent cycle")
            }
        }
    }

    /// Tells the live screens about cycles that were just stored.
    async fn announce(&self, on: On<'_>, machine: Uuid, starts: Vec<i64>) {
        for started_ms in starts {
            on.deps.live.cycle(self.conf.id, machine, started_ms).await;
        }
    }
}
