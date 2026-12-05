//! Spec 002 journal: detector outputs stored once, from a replay or from the live poller.

mod f001_recorder_common;
mod f002_cycles_common;

use std::collections::HashSet;

use app::models::{
    ApplianceProfile, Cycle, CycleStatus, Machine, MachineKind, Plug, Reading, Shop,
};
use app::services::cycles::journal;
use app::services::plug_driver::DriverError;
use app::support::fake::Behaviour;
use f001_recorder_common::Rig;
use f002_cycles_common::{recording, with_tail};
use laravel::model::create;
use laravel::str::Uuid;
use laravel::testing::prelude::*;

async fn all_cycles(machine: Uuid) -> Vec<Cycle> {
    Cycle::of_machine_between(machine, i64::MIN, i64::MAX)
        .await
        .unwrap()
}

#[laravel::test]
async fn f002_us1_as1_replayed_cycle_is_stored_once(_app: Application) {
    let shop = Shop::factory().create().await.unwrap();
    let plug = Plug::factory().recycle(&shop).create().await.unwrap();
    let machine = create!(Machine {
        shop_id: shop.id,
        name: "W1",
        kind: MachineKind::Washer,
        profile_id: ApplianceProfile::shipped_id("lg-front-loader", 1),
    })
    .await
    .unwrap();
    let rec = recording("rec-01.csv");
    let samples = with_tail(&rec.params(), &rec.samples);
    for s in &samples {
        let r = Reading {
            device_id: plug.id,
            ts_ms: s.ts_ms,
            shop_id: shop.id,
            machine_id: Some(machine.id),
            power_w: s.power_w,
            voltage_v: None,
            current_a: None,
            relay_on: true,
        };
        r.record().await.unwrap();
    }

    journal::replay_machine(&machine, i64::MIN, i64::MAX)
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

    journal::replay_machine(&machine, i64::MIN, i64::MAX)
        .await
        .unwrap();
    let again = all_cycles(machine.id).await;
    assert_eq!(again.len(), 1);
    assert_eq!((again[0].id, again[0].ended_ms), (c.id, c.ended_ms));
}

/// rec-01 played through a fake plug one poll a second: each second shows the newest recorded
/// power, and the recording's hole is a stretch where the plug does not answer.
#[laravel::test]
async fn f002_us1_as1_live_poller_records_the_cycle(_app: Application) {
    let mut rig = Rig::new().await;
    let f = rig.register_plug().await;
    let rec = recording("rec-01.csv");
    let samples = with_tail(&rec.params(), &rec.samples);
    let (t0, end) = (samples[0].ts_ms, samples.last().unwrap().ts_ms);
    let (mut i, mut restarted) = (0, false);
    for t in (t0..=end).step_by(1000) {
        while i + 1 < samples.len() && samples[i + 1].ts_ms <= t {
            i += 1;
        }
        let in_hole = i + 1 < samples.len() && samples[i + 1].ts_ms - samples[i].ts_ms > 10_000;
        f.plug.set(|p| {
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
