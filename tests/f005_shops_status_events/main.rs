//! The shop screens (005 AS1-3, AS2, AS3-6, AS4 and 006 US2-AS2): adding a shop, its settings,
//! the status page, a machine's readings and the events list.
use app::support::fake::channel_of;
use laravel::str::Uuid;

use std::sync::Arc;

use app::models::{
    Account, AccountStatus, Event, EventKind, Fitting, GapCause, Machine, Meter, Reading, Shop,
    User,
};
use app::services::{AuditGate, ChannelLive, Clock, LiveFeed, PollState};
use app::support::fake::ManualClock;
use app::support::shop_time;
use laravel::inertia::AssertablePage;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

const ZONE: &str = "Asia/Manila";
const GAP_WORDS: &str = "5–300";

struct Fixture {
    owner: User,
    shop: Shop,
    machine: Machine,
    meter: Meter,
    now: i64,
}

/// An owner, a shop with "Washer 1" and its meter, and a clock the test holds still.
async fn fixture(app: &Application) -> Fixture {
    let now = laravel::now().timestamp().as_millisecond();
    app.swap_as(Arc::new(ManualClock::new(now)) as Arc<dyn Clock>);
    let owner = User::factory().create().await.unwrap();
    let shop = Shop::factory()
        .state(|s, _| s.name("Main"))
        .create()
        .await
        .unwrap();
    let machine = Machine::factory()
        .recycle(&shop)
        .state(|m, _| m.name("Washer 1"))
        .create()
        .await
        .unwrap();
    let meter = Meter::factory()
        .with_channels(1)
        .recycle(&shop)
        .state(|p, _| p.last_ip(Some("10.0.0.5".to_owned())))
        .create()
        .await
        .unwrap();
    create!(Fitting {
        shop_id: shop.id,
        machine_id: machine.id,
        channel_id: channel_of(meter.id, 1),
        from_ms: now - 60_000,
    })
    .await
    .unwrap();
    Fixture {
        owner,
        shop,
        machine,
        meter,
        now,
    }
}

fn reading(f: &Fixture, ts_ms: i64) -> Reading {
    Reading {
        channel_id: channel_of(f.meter.id, 1),
        ts_ms,
        shop_id: f.shop.id,
        machine_id: Some(f.machine.id),
        power_w: 2.0,
        voltage_v: Some(230.0),
        current_a: Some(0.01),
        relay_on: Some(true),
    }
}

/// What the meter's poller would publish.
async fn publish(app: &Application, meter: Uuid, live: ChannelLive) {
    let feed = app.resolve::<LiveFeed>().await;
    feed.update(channel_of(meter, 1), || live, |_| {});
}

async fn open(app: &Application, user: &User, path: &str) -> AssertablePage {
    app.get(path).acting_as(user).await.assert_inertia()
}

mod events;
mod readings;
mod shops;
mod status;
