//! Spec 002 journal: detector outputs stored once, from a replay or from the live poller.

use crate::f001_recorder_common;
use crate::f002_cycles_common;

use std::collections::HashSet;

use app::actions::{machine_channels, meter_enablements};
use app::models::{Cycle, CycleStatus, IncompleteReason, Machine, MachineKind};
use app::services::cycles::journal;
use app::services::meter_driver::DriverError;
use app::support::fake::Behaviour;
use f001_recorder_common::{Rig, channel};
use f002_cycles_common::{recording, store, with_tail};
use laravel::str::Uuid;
use laravel::testing::prelude::*;

async fn all_cycles(machine: Uuid) -> Vec<Cycle> {
    Cycle::of_machine_between(machine, i64::MIN, i64::MAX)
        .await
        .unwrap()
}

#[laravel::test]
async fn f002_us1_as1_replayed_cycle_is_stored_once(_app: Application) {
    let m = store::metered(MachineKind::Washer, "lg-front-loader").await;
    let machine = &m.machine;
    let rec = recording("rec-01.csv");
    let samples = with_tail(&rec.params(), &rec.samples);
    m.record(&samples).await;

    journal::replay_machine(machine, i64::MIN, i64::MAX)
        .await
        .unwrap();
    let first = all_cycles(machine.id).await;
    assert_eq!(first.len(), 1, "{first:?}");
    let c = &first[0];
    assert_eq!(c.status, CycleStatus::Complete);
    assert!(c.spans_gap, "rec-01 has a hole mid-cycle");
    let stored: HashSet<i64> = samples.iter().map(|s| s.ts_ms).collect();
    assert!(stored.contains(&c.started_ms));
    assert!(stored.contains(&c.ended_ms.unwrap()));

    journal::replay_machine(machine, i64::MIN, i64::MAX)
        .await
        .unwrap();
    let again = all_cycles(machine.id).await;
    assert_eq!(again.len(), 1);
    assert_eq!((again[0].id, again[0].ended_ms), (c.id, c.ended_ms));
}

/// rec-01 played through a fake meter one poll a second: each second shows the newest recorded
/// power, and the recording's hole is a stretch where the meter does not answer.
#[laravel::test]
async fn f002_us1_as1_live_poller_records_the_cycle(_app: Application) {
    let mut rig = Rig::new().await;
    let f = rig.register_meter().await;
    let rec = recording("rec-01.csv");
    let samples = with_tail(&rec.params(), &rec.samples);
    let (t0, end) = (samples[0].ts_ms, samples.last().unwrap().ts_ms);
    let (mut i, mut restarted) = (0, false);
    for t in (t0..=end).step_by(1000) {
        while i + 1 < samples.len() && samples[i + 1].ts_ms <= t {
            i += 1;
        }
        let in_hole = i + 1 < samples.len() && samples[i + 1].ts_ms - samples[i].ts_ms > 10_000;
        f.meter.set(|p| {
            p.power_w = samples[i].power_w;
            p.behaviour = if in_hole {
                Behaviour::Fail(DriverError::Unreachable("bench hole".into()))
            } else {
                Behaviour::Ok
            };
        });
        rig.step().await;
        if !restarted && i >= samples.len() / 2 && !in_hole {
            assert_eq!(
                all_cycles(f.machine).await.len(),
                1,
                "open before the restart"
            );
            rig.restart().await;
            restarted = true;
        }
    }
    rig.stop().await;

    let live = all_cycles(f.machine).await;
    assert_eq!(live.len(), 1, "{live:?}");
    assert_eq!(live[0].status, CycleStatus::Complete);

    // A fresh replay of the stored readings decides the same cycle, so adds nothing.
    let machine = Machine::find(f.machine).await.unwrap().unwrap();
    journal::replay_machine(&machine, i64::MIN, i64::MAX)
        .await
        .unwrap();
    let replayed = all_cycles(f.machine).await;
    assert_eq!(replayed.len(), 1, "{replayed:?}");
    assert_eq!(replayed[0].ended_ms, live[0].ended_ms);
}

/// Moving the meter to another machine mid-cycle ends the cycle there; the new machine starts
/// with nothing carried over.
#[laravel::test]
async fn f002_us3_meter_moved_mid_cycle_closes_incomplete(_app: Application) {
    let rig = Rig::new().await;
    let f = rig.register_meter().await;
    let rec = recording("rec-01.csv");
    let m = rec.marks[0];
    let to = rec.index_of(m.start_ms) + 120;
    for s in &rec.samples[..to] {
        f.meter.set(|p| p.power_w = s.power_w);
        rig.step().await;
    }
    let open = all_cycles(f.machine).await;
    assert_eq!(open.len(), 1, "open before the move: {open:?}");
    assert_eq!(open[0].ended_ms, None);

    let other = Machine::find(rig.machine(&f.shop).await)
        .await
        .unwrap()
        .unwrap();
    let now = rig.now();
    machine_channels::change(
        rig.owner.id,
        &other,
        Some(channel(f.device).await),
        true,
        now,
        &rig.recorder,
    )
    .await
    .unwrap();
    rig.settle().await;
    f.meter.set(|p| p.power_w = rec.standby_w());
    rig.run_secs(5).await;
    rig.stop().await;

    let closed = all_cycles(f.machine).await;
    assert_eq!(closed.len(), 1);
    assert_eq!(closed[0].status, CycleStatus::Incomplete);
    assert_eq!(
        closed[0].incomplete_reason,
        Some(IncompleteReason::MeterChanged)
    );
    assert!(closed[0].ended_ms.is_some_and(|e| e <= now));
    assert!(all_cycles(other.id).await.is_empty());
}

/// Plays the first part of rec-01's cycle through the meter and returns the open cycle's start.
async fn open_cycle(rig: &Rig, f: &f001_recorder_common::Fixture) -> i64 {
    let rec = recording("rec-01.csv");
    let to = rec.index_of(rec.marks[0].start_ms) + 120;
    for s in &rec.samples[..to] {
        f.meter.set(|p| p.power_w = s.power_w);
        rig.step().await;
    }
    let open = all_cycles(f.machine).await;
    assert_eq!(open.len(), 1, "open: {open:?}");
    assert_eq!(open[0].ended_ms, None);
    open[0].started_ms
}

fn ended_in_gap(c: &Cycle, before: i64) {
    assert_eq!(c.status, CycleStatus::Incomplete, "{c:?}");
    assert_eq!(c.incomplete_reason, Some(IncompleteReason::EndInGap));
    assert!(c.ended_ms.is_some_and(|e| e <= before), "{c:?}");
}

/// US3-AS8: a meter that stops answering mid-cycle ends the cycle once the profile's abandon
/// wait has passed with no reading.
#[laravel::test]
async fn f002_us3_as8_unreachable_meter_ends_the_open_cycle(_app: Application) {
    let rig = Rig::new().await;
    let f = rig.register_meter().await;
    open_cycle(&rig, &f).await;
    let last = rig.now();
    let wait = recording("rec-01.csv").params().abandon_quiet_ms();
    f.meter
        .set(|p| p.behaviour = Behaviour::Fail(DriverError::Unreachable("gone".into())));
    rig.run_secs((wait / 1000 - 30) as u32).await;
    assert_eq!(all_cycles(f.machine).await[0].ended_ms, None, "too early");
    rig.run_secs(60).await;
    rig.stop().await;

    let closed = all_cycles(f.machine).await;
    assert_eq!(closed.len(), 1, "{closed:?}");
    ended_in_gap(&closed[0], last);
}

/// US3-AS8: disabling the meter mid-cycle ends the cycle at once.
#[laravel::test]
async fn f002_us3_as8_disabled_meter_ends_the_open_cycle(_app: Application) {
    let rig = Rig::new().await;
    let f = rig.register_meter().await;
    open_cycle(&rig, &f).await;
    let now = rig.now();
    let meter = app::models::Meter::find(f.device).await.unwrap().unwrap();
    meter_enablements::disable(rig.owner.id, meter, &rig.recorder, now)
        .await
        .unwrap();
    rig.stop().await;

    let closed = all_cycles(f.machine).await;
    assert_eq!(closed.len(), 1, "{closed:?}");
    ended_in_gap(&closed[0], now);
}
