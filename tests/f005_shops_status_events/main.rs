//! The shop screens (005 AS1-3, AS2, AS3-6, AS4 and 006 US2-AS2): adding a shop, its settings,
//! the status page and the events list. Ported from tests/Feature/Ui/{As2StatusTest,
//! As4EventsTest,OldAddressesTest}.php and the shop parts of As1SetupTest, As3ManageTest and
//! ServerValidationTest.

use std::sync::Arc;

use app::models::{
    Account, AccountStatus, Assignment, Event, EventKind, GapCause, Machine, Plug, Reading, Shop,
    User,
};
use app::services::{AuditGate, Clock, LiveFeed, PlugLive, PollState};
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
    plug: Plug,
    now: i64,
}

/// An owner, a shop with "Washer 1" and its plug, and a clock the test holds still.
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
    let plug = Plug::factory()
        .recycle(&shop)
        .state(|p, _| p.last_ip(Some("10.0.0.5".to_owned())))
        .create()
        .await
        .unwrap();
    create!(Assignment {
        shop_id: shop.id,
        machine_id: machine.id,
        device_id: plug.id,
        from_ms: now - 60_000,
    })
    .await
    .unwrap();
    Fixture {
        owner,
        shop,
        machine,
        plug,
        now,
    }
}

fn reading(f: &Fixture, ts_ms: i64) -> Reading {
    Reading {
        device_id: f.plug.id,
        ts_ms,
        shop_id: f.shop.id,
        machine_id: Some(f.machine.id),
        power_w: 2.0,
        voltage_v: Some(230.0),
        current_a: Some(0.01),
        relay_on: true,
    }
}

/// What the plug's poller would publish.
async fn publish(app: &Application, plug: i64, live: PlugLive) {
    let feed = app.resolve::<LiveFeed>().await;
    feed.update(plug, || live, |_| {});
}

async fn open(app: &Application, user: &User, path: &str) -> AssertablePage {
    app.get(path).acting_as(user).await.assert_inertia()
}

mod events;
mod shops;
mod status;
