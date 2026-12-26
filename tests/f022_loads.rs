//! 022 SC-006: machines that run at the same time on the channels of one meter have the cycles
//! that they have on a meter each.

mod f001_recorder_common;
mod f002_cycles_common;

use app::models::{ApplianceProfile, Cycle};
use app::support::fake::{FAKE_NO_SIGN_IN, FAKE_THREE_CHANNELS, FAKE_TWO_CHANNELS, MeterState};
use f001_recorder_common::*;
use f002_cycles_common::samples;
use laravel::str::Uuid;
use laravel::testing::prelude::*;

/// Standby after the recordings, so that every cycle has ended.
const AFTER_S: usize = 900;

struct Load {
    /// Power of each second.
    watts: Vec<f64>,
    profile: &'static str,
    cycles: usize,
}

impl Load {
    fn of(file: &str, profile: &'static str, cycles: usize) -> Self {
        let samples = samples(file);
        let first = samples[0].ts_ms;
        let secs = (samples.last().unwrap().ts_ms - first) / 1000;
        // The value that was last read, as a meter shows it between two of its own refreshes.
        let at = |ms: i64| samples.partition_point(|s| s.ts_ms <= first + ms) - 1;
        Self {
            watts: (0..=secs).map(|s| samples[at(s * 1000)].power_w).collect(),
            profile,
            cycles,
        }
    }

    /// The newest shipped version of its profile, as a new machine gets it.
    fn profile_id(&self) -> Uuid {
        let version = if self.profile == "lg-front-loader" {
            2
        } else {
            1
        };
        ApplianceProfile::shipped_id(self.profile, version)
    }

    fn at(&self, second: usize) -> f64 {
        self.watts.get(second).copied().unwrap_or(0.0)
    }
}

/// Start, end and flags of a machine's cycles.
async fn cycles(machine: Uuid) -> Vec<(i64, Option<i64>, String)> {
    let all = Cycle::of_machine_between(machine, 0, i64::MAX).await;
    let mut all: Vec<_> = all
        .unwrap()
        .into_iter()
        .map(|c| {
            (
                c.started_ms,
                c.ended_ms,
                format!(
                    "{:?} {:?} {:?} {:?}",
                    c.status, c.incomplete_reason, c.energy_wh, c.peak_w
                ),
            )
        })
        .collect();
    all.sort();
    all
}

/// Plays the loads on one meter with a channel for each, and beside it on a meter for each.
async fn play(model: &str, loads: &[Load]) {
    let t = Rig::new().await;
    let shop = t.shop().await;
    let mut together = Vec::new();
    let mut alone = Vec::new();
    for load in loads {
        let profile = load.profile_id();
        together.push(t.machine_with(&shop, profile).await);
        alone.push(t.machine_with(&shop, profile).await);
    }
    let state = MeterState::of(model, "A8:42:A1:00:22:10", OWN_PASSWORD);
    let one = t
        .install(shop.clone(), state, "10.0.22.10", together.clone())
        .await;
    let mut each = Vec::new();
    for (i, machine) in alone.iter().enumerate() {
        let state = MeterState::of(FAKE_NO_SIGN_IN, &format!("A8:42:A1:00:22:2{i}"), "");
        let ip = format!("10.0.22.2{i}");
        each.push(t.install(shop.clone(), state, &ip, vec![*machine]).await);
    }

    let secs = loads.iter().map(|l| l.watts.len()).max().unwrap() + AFTER_S;
    for second in 0..secs {
        for (i, load) in loads.iter().enumerate() {
            let power_w = load.at(second);
            one.meter.set(|m| m.channels[i].power_w = power_w);
            each[i].meter.set(|m| m.power_w = power_w);
        }
        t.step().await;
    }

    for (i, load) in loads.iter().enumerate() {
        let of = cycles(together[i]).await;
        assert_eq!(of.len(), load.cycles, "channel {}: {of:?}", i + 1);
        assert_eq!(of, cycles(alone[i]).await, "channel {}", i + 1);
    }
    t.stop().await;
}

#[laravel::test]
async fn f022_sc006_two_loads_at_once_have_the_cycles_they_have_alone(_app: Application) {
    let loads = [
        Load::of("rec-07.csv", "lg-front-loader", 1),
        Load::of("rec-08.csv", "bench-dryer", 1),
    ];
    play(FAKE_TWO_CHANNELS, &loads).await;
}

#[laravel::test]
async fn f022_sc006_three_loads_at_once_have_the_cycles_they_have_alone(_app: Application) {
    let loads = [
        Load::of("rec-06.csv", "lg-front-loader", 1),
        Load::of("rec-09.csv", "bench-dryer", 3),
        Load::of("rec-05.csv", "lg-front-loader", 1),
    ];
    play(FAKE_THREE_CHANNELS, &loads).await;
}
