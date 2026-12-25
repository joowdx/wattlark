//! 009: one plain status per machine, on every page that shows a machine.
use app::support::fake::channel_of;
use std::sync::Arc;

use app::models::{Cycle, Fitting, Machine, Meter, Reading, Shop, User, Witness};
use app::services::{ChannelLive, Clock, LiveFeed, PollState};
use app::support::fake::ManualClock;
use laravel::inertia::AssertablePage;
use laravel::model::create;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::Value;

const MIN: i64 = 60_000;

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
    let shop = Shop::factory().create().await.unwrap();
    let machine = Machine::factory()
        .recycle(&shop)
        .state(|m, _| m.name("Washer 1"))
        .create()
        .await
        .unwrap();
    let meter = Meter::factory()
        .with_channels(1)
        .recycle(&shop)
        .create()
        .await
        .unwrap();
    create!(Fitting {
        shop_id: shop.id,
        machine_id: machine.id,
        channel_id: channel_of(meter.id, 1),
        from_ms: now - 120 * MIN,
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

impl Fixture {
    fn witness(&self) -> Witness {
        Witness {
            shop_id: self.shop.id,
            machine_id: self.machine.id,
            channel_id: channel_of(self.meter.id, 1),
            profile_id: self.machine.profile_id,
            profile_validated: true,
        }
    }

    fn reading(&self, ts_ms: i64) -> Reading {
        Reading {
            channel_id: channel_of(self.meter.id, 1),
            ts_ms,
            shop_id: self.shop.id,
            machine_id: Some(self.machine.id),
            power_w: 2.0,
            voltage_v: Some(230.0),
            current_a: Some(0.01),
            relay_on: Some(true),
        }
    }

    /// The meter as its poller would publish it.
    fn live(&self, state: PollState, since_ms: i64) -> ChannelLive {
        ChannelLive {
            meter: self.meter.id,
            shop: self.shop.id,
            account: self.meter.account_id,
            machine: Some(self.machine.id),
            state,
            gap_cause: None,
            since_ms,
            ip: None,
            last_reading: Some(self.reading(self.now - 1_000)),
            tick_mono: 0,
            status: None,
        }
    }
}

async fn publish(app: &Application, meter: Uuid, live: ChannelLive) {
    let feed = app.resolve::<LiveFeed>().await;
    feed.update(channel_of(meter, 1), || live, |_| {});
}

async fn open(app: &Application, user: &User, path: &str) -> AssertablePage {
    app.get(path).acting_as(user).await.assert_inertia()
}

/// The status page's `status` of the machine named `name`.
async fn status_of(app: &Application, f: &Fixture, name: &str) -> Value {
    let page = open(app, &f.owner, &format!("/shops/{}/status", f.shop.id)).await;
    let machines = page.prop("machines").unwrap().as_array().unwrap().clone();
    machines
        .into_iter()
        .find(|m| m["name"] == name)
        .unwrap_or_else(|| panic!("{name} not on the page"))["status"]
        .clone()
}

async fn open_cycle(f: &Fixture, started_ms: i64) {
    Cycle::open(f.witness(), started_ms).await.unwrap();
}

/// 009 SC-006: no screen says "Not recording", whatever the meter's state.
#[laravel::test]
async fn f009_sc006_no_screen_says_not_recording(app: Application) {
    let f = fixture(&app).await;
    let live = ChannelLive {
        gap_cause: Some(app::models::GapCause::MeterUnreachable),
        ..f.live(PollState::Gap, f.now - 5 * MIN)
    };
    publish(&app, f.meter.id, live).await;
    let shop = f.shop.id;
    for path in [
        format!("/shops/{shop}/status"),
        format!("/shops/{shop}/machines/{}/readings", f.machine.id),
        format!("/shops/{shop}/meters"),
        format!("/shops/{shop}/events"),
    ] {
        let html = app.get(&path).acting_as(&f.owner).await.text();
        assert!(html.contains("Offline"), "{path} says no Offline");
        assert!(!html.contains("Not recording"), "{path} says Not recording");
    }
}

mod us1;
mod us2;
mod us3;
mod us4;
mod us5;
