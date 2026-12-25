//! 009 R3: the live feed re-derives each machine's status on every change and every poll tick, so
//! Finished turns Idle with no timer of its own. (Every poll tick, failing ones included, ends in
//! `Poller::publish`, so `update` runs through a gap too.)
use app::support::fake::channel_of;
use std::sync::Arc;

use app::actions::machine_statuses::StatusCode;
use app::models::{Cycle, CycleClosing, Machine, Meter, Reading, Shop, Witness};
use app::services::{ChannelLive, Clock, LiveFeed, LiveKind, LiveMsg, PollState, QueueNews};
use app::support::fake::ManualClock;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use tokio::sync::broadcast::Receiver;

const MIN: i64 = 60_000;

struct Kit {
    now: i64,
    clock: Arc<ManualClock>,
    feed: LiveFeed,
    meter: Uuid,
    w: Witness,
}

async fn kit() -> Kit {
    let shop = Shop::factory().create().await.unwrap();
    let machine = Machine::factory().recycle(&shop).create().await.unwrap();
    let meter = Meter::factory()
        .with_channels(1)
        .recycle(&shop)
        .create()
        .await
        .unwrap();
    let clock = Arc::new(ManualClock::now());
    let now = clock.wall_ms();
    let feed = LiveFeed::new(clock.clone(), QueueNews::new(now));
    feed.set_run_start(now - 60 * MIN);
    let w = Witness {
        shop_id: shop.id,
        machine_id: machine.id,
        channel_id: channel_of(meter.id, 1),
        profile_id: machine.profile_id,
        profile_validated: true,
    };
    Kit {
        now,
        clock,
        feed,
        meter: meter.id,
        w,
    }
}

fn reading(w: &Witness, ts_ms: i64) -> Reading {
    Reading {
        channel_id: w.channel_id,
        ts_ms,
        shop_id: w.shop_id,
        machine_id: Some(w.machine_id),
        power_w: 3.0,
        voltage_v: None,
        current_a: None,
        relay_on: Some(true),
    }
}

/// What the meter's poller publishes on a tick.
fn tick(k: &Kit) {
    let w = k.w;
    let now = k.clock.wall_ms();
    k.feed.update(
        k.w.channel_id,
        || ChannelLive {
            meter: k.meter,
            shop: w.shop_id,
            account: None,
            machine: Some(w.machine_id),
            state: PollState::Recording,
            gap_cause: None,
            since_ms: k.now - 60 * MIN,
            ip: None,
            last_reading: None,
            tick_mono: 0,
            status: None,
        },
        |l| {
            l.last_reading = Some(reading(&w, now));
            l.tick_mono += 1;
        },
    );
}

fn states(rx: &mut Receiver<LiveMsg>) -> Vec<StatusCode> {
    std::iter::from_fn(|| rx.try_recv().ok())
        .filter(|m| m.kind == LiveKind::State)
        .map(|m| m.live.status.expect("a machine's meter has a status").code)
        .collect()
}

#[laravel::test]
async fn finished_after_a_cycle_ends_then_idle_fifteen_minutes_later(_app: Application) {
    let k = kit().await;
    tick(&k);
    let mut rx = k.feed.subscribe();

    Cycle::open(k.w, k.now - 40 * MIN).await.unwrap();
    k.feed
        .cycle(k.w.channel_id, k.w.machine_id, k.now - 40 * MIN)
        .await;
    assert_eq!(states(&mut rx), [StatusCode::Running]);

    let closing = CycleClosing {
        ended_ms: k.now,
        reason: None,
        energy_wh: 1.0,
        peak_w: 1.0,
    };
    Cycle::close(k.w.machine_id, k.now - 40 * MIN, closing)
        .await
        .unwrap();
    k.feed
        .cycle(k.w.channel_id, k.w.machine_id, k.now - 40 * MIN)
        .await;
    assert_eq!(states(&mut rx), [StatusCode::Finished]);

    k.clock.advance(15 * MIN - 1000);
    tick(&k);
    assert_eq!(states(&mut rx), [], "still finished: nothing to send");

    k.clock.advance(1000);
    tick(&k);
    assert_eq!(states(&mut rx), [StatusCode::Idle]);
}

#[laravel::test]
async fn an_unchanged_status_sends_nothing(_app: Application) {
    let k = kit().await;
    tick(&k);
    let mut rx = k.feed.subscribe();
    k.clock.advance(MIN);
    tick(&k);
    tick(&k);
    assert_eq!(states(&mut rx), []);
}

#[laravel::test]
async fn connecting_until_the_first_reading_of_this_run(_app: Application) {
    let k = kit().await;
    let mut rx = k.feed.subscribe();
    let w = k.w;
    let init = || ChannelLive {
        meter: k.meter,
        shop: w.shop_id,
        account: None,
        machine: Some(w.machine_id),
        state: PollState::Recording,
        gap_cause: None,
        since_ms: k.now,
        ip: None,
        last_reading: Some(reading(&w, k.now - 61 * MIN)),
        tick_mono: 0,
        status: None,
    };
    k.feed.update(k.w.channel_id, init, |_| {});
    let live = k.feed.get(k.w.channel_id).unwrap();
    let status = live.status.unwrap();
    assert_eq!(
        (status.code, status.since_ms),
        (StatusCode::Connecting, k.now - 60 * MIN)
    );
    tick(&k);
    assert_eq!(states(&mut rx), [StatusCode::Connecting, StatusCode::Idle]);
}

#[laravel::test]
async fn a_disabled_meter_is_announced_disabled(_app: Application) {
    let k = kit().await;
    let mut rx = k.feed.subscribe();
    let w = k.w;
    k.feed.announce(
        k.w.channel_id,
        ChannelLive {
            meter: k.meter,
            shop: w.shop_id,
            account: None,
            machine: Some(w.machine_id),
            state: PollState::Disabled,
            gap_cause: None,
            since_ms: k.now,
            ip: None,
            last_reading: None,
            tick_mono: 0,
            status: None,
        },
    );
    assert_eq!(states(&mut rx), [StatusCode::Disabled]);
}

#[laravel::test]
async fn an_offline_meter_carries_its_next_step(_app: Application) {
    let k = kit().await;
    let w = k.w;
    let account = Uuid::from_u128(42);
    k.feed.update(
        k.w.channel_id,
        || ChannelLive {
            meter: k.meter,
            shop: w.shop_id,
            account: Some(account),
            machine: Some(w.machine_id),
            state: PollState::Gap,
            gap_cause: Some(app::models::GapCause::AuthFailed),
            since_ms: k.now - MIN,
            ip: None,
            last_reading: Some(reading(&w, k.now - 2 * MIN)),
            tick_mono: 0,
            status: None,
        },
        |_| {},
    );
    let status = k.feed.get(k.w.channel_id).unwrap().status.unwrap();
    assert_eq!(status.code, StatusCode::Offline);
    assert_eq!(
        status.next.unwrap().href,
        format!("/shops/{}/meters#account-{account}", w.shop_id)
    );
}
