//! 001 US2 (old `us2_witness.rs`, first half): every loss of metering is recorded as a gap with
//! its cause (US2-AS1 … US2-AS4). AS5 … AS8 are in `f001_witness_events.rs`.

use crate::f001_recorder_common;

use app::models::{EventKind, GapCause};
use app::services::{Diagnosis, DriverError};
use app::support::fake::Behaviour;
use f001_recorder_common::*;
use laravel::testing::prelude::*;

fn unreachable_meter() -> Behaviour {
    Behaviour::Fail(DriverError::Unreachable("no answer".into()))
}

#[laravel::test]
async fn us2_as1_unplug_records_plug_restarted_gap(_app: Application) {
    let t = Rig::new().await;
    let f = t.register_meter().await;
    t.run_secs(5).await;
    let last = last_reading_ms(f.device).await;

    // Unplugged for 60 s: no answer at all, then it boots with a fresh on-time.
    f.meter.set(|s| s.behaviour = unreachable_meter());
    t.run_secs(60).await;
    let unplugged_until = t.now();
    f.meter.set(|s| {
        s.behaviour = Behaviour::Ok;
        s.on_time_s = 3;
    });
    t.run_secs(3).await;

    let ev = events_for(f.device).await;
    let g = gaps(&ev);
    assert_eq!(g.len(), 1, "one gap: {ev:?}");
    let g = g[0];
    assert_eq!(g.cause, Some(GapCause::MeterRestarted), "{g:?}");
    assert_eq!(g.started_ms, last);
    let back = first_reading_from(f.device, unplugged_until).await;
    assert_eq!(g.ended_ms, Some(back));
    assert!(back - g.started_ms >= 60_000);
    assert_eq!(g.machine_id, Some(f.machine));
    assert!(
        of_kind(&ev, EventKind::MeterRestarted).is_empty(),
        "the restart refines the gap, no second event"
    );
    t.stop().await;
}

#[laravel::test]
async fn us2_as2_meter_off_wifi_records_meter_unreachable_until_readings_resume(_app: Application) {
    let t = Rig::new().await;
    let f = t.register_meter().await;
    t.run_secs(3).await;
    let last = last_reading_ms(f.device).await;

    f.meter.set(|s| s.behaviour = unreachable_meter());
    t.run_secs(15).await;
    let ev = events_for(f.device).await;
    let g = gaps(&ev);
    assert_eq!(g.len(), 1, "{ev:?}");
    assert_eq!(g[0].cause, Some(GapCause::MeterUnreachable));
    assert_eq!(g[0].started_ms, last);
    assert_eq!(g[0].ended_ms, None, "open while the meter is away");
    assert_eq!(
        t.diag.calls(),
        vec![Some(METER_IP.to_string())],
        "diagnosed once"
    );

    t.run_secs(30).await;
    let ev = events_for(f.device).await;
    assert_eq!(gaps(&ev).len(), 1, "still one gap");
    assert_eq!(gaps(&ev)[0].ended_ms, None);

    let back_from = t.now();
    f.meter.set(|s| s.behaviour = Behaviour::Ok);
    t.run_secs(2).await;
    let ev = events_for(f.device).await;
    let g = gaps(&ev);
    assert_eq!(g.len(), 1);
    assert_eq!(g[0].cause, Some(GapCause::MeterUnreachable));
    assert_eq!(
        g[0].ended_ms,
        Some(first_reading_from(f.device, back_from).await)
    );
    t.stop().await;
}

#[laravel::test]
async fn us2_as3_server_network_loss_is_server_offline(_app: Application) {
    let t = Rig::new().await;
    let f = t.register_meter().await;
    t.run_secs(3).await;

    t.lan.set_reachable(false);
    t.diag.set_default(Diagnosis::ServerOffline(
        "server has no route to the meter's network".into(),
    ));
    t.run_secs(15).await;
    t.lan.set_reachable(true);
    t.run_secs(2).await;

    let ev = events_for(f.device).await;
    let g = gaps(&ev);
    assert_eq!(g.len(), 1, "{ev:?}");
    assert_eq!(g[0].cause, Some(GapCause::ServerOffline));
    assert!(g[0].ended_ms.is_some());
    assert!(g[0].detail.contains("no route"), "{}", g[0].detail);
    t.stop().await;
}

#[laravel::test]
async fn us2_as4_server_stopped_for_5_minutes_records_server_stopped_for_every_meter(
    _app: Application,
) {
    let mut t = Rig::new().await;
    let f = t.register_meter().await;
    let mac2 = "AA:BB:CC:DD:EE:02";
    t.add_meter("192.168.1.51", mac2);
    let d2 = t.scan_and_register(f.shop.id, f.account, mac2, None).await;
    t.run_secs(5).await;
    let last = [last_reading_ms(f.device).await, last_reading_ms(d2).await];

    t.restart_after(5 * 60_000).await;
    let restarted_at = t.now();
    t.run_secs(3).await;

    for (dev, last) in [f.device, d2].into_iter().zip(last) {
        let ev = events_for(dev).await;
        let g = gaps(&ev);
        assert_eq!(g.len(), 1, "device {dev}: {ev:?}");
        assert_eq!(g[0].cause, Some(GapCause::ServerStopped));
        assert_eq!(g[0].started_ms, last);
        let ended = g[0].ended_ms.expect("closed");
        assert!(ended >= restarted_at, "covers the whole stop");
        assert!(ended - last >= 5 * 60_000);
        let next = first_reading_from(dev, last + 1).await;
        assert!(ended <= next, "does not cover readings");
    }
    t.stop().await;
}
