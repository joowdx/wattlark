//! 022 SC-006: machines that run at the same time on the channels of one meter have the cycles
//! that they have on a meter each. SC-005: a load has as many cycles on a Shelly as on a Tapo.

use crate::f001_recorder_common;
use crate::f002_cycles_common;
use crate::f022_common::shelly;
use crate::shelly_meter;
use crate::tplink_meter;

use std::ops::Range;
use std::sync::Arc;

use app::actions::accounts::{self, NewAccount};
use app::models::{ApplianceProfile, Cycle, EventKind};
use app::services::Secret;
use app::services::cycles::Sample;
use app::support::fake::{FAKE_NO_SIGN_IN, FAKE_THREE_CHANNELS, FAKE_TWO_CHANNELS, MeterState};
use app::support::shelly::ShellyDriver;
use app::support::tplink::{self, TplinkDriver};
use f001_recorder_common::*;
use f002_cycles_common::{GAP_MS, profile_file, recordings, samples};
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::json;
use shelly::Had;
use shelly_meter::{FakeShelly, Line};
use tplink_meter::{FakeMeter as FakeTapo, Kind, USERNAME};

/// Standby after the recordings, so that every cycle has ended.
const AFTER_S: usize = 900;

struct Load {
    /// Power of each second.
    watts: Vec<f64>,
    /// Seconds in which the recorded meter told nothing for longer than a shop allows.
    lost: Vec<Range<usize>>,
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
        let second = |s: &Sample| usize::try_from((s.ts_ms - first) / 1000).unwrap();
        let pairs = samples.windows(2);
        let lost = pairs.filter(|w| w[1].ts_ms - w[0].ts_ms > GAP_MS);
        Self {
            lost: lost.map(|w| second(&w[0]) + 1..second(&w[1])).collect(),
            watts: (0..=secs).map(|s| samples[at(s * 1000)].power_w).collect(),
            profile,
            cycles,
        }
    }

    fn at(&self, second: usize) -> f64 {
        self.watts.get(second).copied().unwrap_or(0.0)
    }

    fn is_lost(&self, second: usize) -> bool {
        self.lost.iter().any(|l| l.contains(&second))
    }
}

/// The profile that a new machine of this kind gets.
fn newest(key: &str) -> Uuid {
    ApplianceProfile::shipped_id(key, profile_file(key).version)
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
        let profile = newest(load.profile);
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

/// Plays these recordings side by side, each through a simulated Tapo and a simulated Shelly that
/// the real drivers read on loopback.
async fn through_both_makers(files: &[&str]) {
    let mut t = Rig::new().await;
    let tapo = TplinkDriver::new(tplink::transports(&[]).unwrap());
    t.drivers = t.drivers.clone().with_meters(Arc::new(tapo));
    t.drivers = t.drivers.clone().with_meters(Arc::new(ShellyDriver));
    t.restart().await;
    let shop = t.shop().await;
    let login = NewAccount {
        vendor: "tapo".into(),
        username: USERNAME.into(),
        password: Secret::new(OWN_PASSWORD.into()),
    };
    let account = accounts::create(t.owner.id, shop.id, &login, &t.secrets, t.now()).await;
    let account = account.unwrap().id;

    let mut played = Vec::new();
    let recorded = recordings().into_iter();
    for (n, r) in recorded
        .filter(|r| files.contains(&r.file.as_str()))
        .enumerate()
    {
        let profile = newest(&r.profile);
        let (on_tapo, on_shelly) = (
            t.machine_with(&shop, profile).await,
            t.machine_with(&shop, profile).await,
        );
        let (one, other) = (
            format!("A8:42:A1:00:22:1{n}"),
            format!("A8:42:A1:00:22:2{n}"),
        );
        let tapo = FakeTapo::start(Kind::Klap, "ok", OWN_PASSWORD);
        tapo.set(|m| (m.mac, m.relay_on, m.power_w) = (Some(one.clone()), Some(true), Some(0.0)));
        let shelly = FakeShelly::start("plus_1pm", Some(OWN_PASSWORD)).await;
        shelly.set_mac(&other);
        shelly.set_powers(&json!(0.0));
        let had = Had {
            driver: "tapo",
            model: "P110M",
            mac: &one,
            ip: &tapo.address(),
            account: Some(account),
            password: None,
        };
        had.on(&t, shop.id, on_tapo).await;
        let had = Had {
            driver: "shelly",
            model: "SNSW-001P16EU",
            mac: &other,
            ip: &shelly.address(),
            account: None,
            password: Some(OWN_PASSWORD),
        };
        had.on(&t, shop.id, on_shelly).await;
        let load = Load::of(&r.file, "", r.marks.len());
        played.push((r.file, load, (tapo, on_tapo), (shelly, on_shelly)));
    }
    assert_eq!(played.len(), files.len());

    let longest = played.iter().map(|(_, load, ..)| load.watts.len()).max();
    for second in 0..longest.unwrap() + AFTER_S {
        for (_, load, (tapo, _), (shelly, _)) in &played {
            let power_w = load.at(second);
            let lost = load.is_lost(second);
            tapo.set(|m| (m.power_w, m.cut) = (Some(power_w), lost));
            shelly.set_powers(&json!(power_w));
            shelly.set(|m| m.line = if lost { Line::Gone } else { Line::Good });
        }
        t.step().await;
    }

    for (file, load, (_, on_tapo), (_, on_shelly)) in &played {
        let (tapo, shelly) = (cycles(*on_tapo).await, cycles(*on_shelly).await);
        assert_eq!(tapo.len(), load.cycles, "{file} on the Tapo: {tapo:?}");
        assert_eq!(
            shelly.len(),
            load.cycles,
            "{file} on the Shelly: {shelly:?}"
        );
    }
    let longer = played.iter().flat_map(|(_, load, ..)| &load.lost);
    let lost = longer.filter(|l| l.len() > 10).count();
    let gaps = shop_events(shop.id, EventKind::Gap).await;
    assert_eq!(gaps.len(), 2 * lost, "all else was read: {gaps:?}");
    t.stop().await;
}

#[laravel::test]
async fn f022_sc005_every_short_load_has_the_same_cycles_on_both_makers(_app: Application) {
    #[rustfmt::skip]
    let files = [
        "rec-01.csv", "rec-02.csv", "rec-03.csv", "rec-04.csv", "rec-05.csv", "rec-06.csv", "rec-07.csv",
        "rec-08.csv", "rec-09.csv",
    ];
    through_both_makers(&files).await;
}

/// Each of these is three washes one after the other.
#[laravel::test]
async fn f022_sc005_every_long_load_has_the_same_cycles_on_both_makers(_app: Application) {
    through_both_makers(&["rec-10.csv", "rec-11.csv", "rec-12.csv"]).await;
}
