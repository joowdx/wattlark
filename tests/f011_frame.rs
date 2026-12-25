//! 011 AS3-5, AS3-7 and AS4-4 on the server: `frame`, what the side list and the bottom bar show on
//! every owner page (contracts/routes.md).

mod f011_common;

use app::support::fake::channel_of;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::models::{
    Cycle, CycleClosing, Fitting, GapCause, Machine, Meter, Reading, Shop, User, Witness,
};
use app::services::{ChannelLive, Clock, LiveFeed, PollState};
use app::support::fake::ManualClock;
use f011_common::f010::f003::*;
use f011_common::*;
use laravel::db;
use laravel::inertia::AssertablePage;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const MIN: i64 = 60_000;

async fn clock(app: &Application) -> i64 {
    let now = laravel::now().timestamp().as_millisecond();
    app.swap_as(Arc::new(ManualClock::new(now)) as Arc<dyn Clock>);
    now
}

async fn events(app: &Application, user: &User, shop: &Shop) -> AssertablePage {
    app.get(format!("/shops/{}/events", shop.id))
        .acting_as(user)
        .await
        .assert_inertia()
}

fn names(page: &AssertablePage) -> Vec<String> {
    let machines = page.prop("frame.machines").and_then(Value::as_array);
    let machines = machines.expect("the frame lists the machines");
    let name = |m: &Value| m["name"].as_str().unwrap_or_default().to_owned();
    machines.iter().map(name).collect()
}

async fn machine(shop: &Shop, name: &str) -> Machine {
    let name = name.to_owned();
    Machine::factory()
        .recycle(shop)
        .state(move |m, _| m.name(name.clone()))
        .create()
        .await
        .unwrap()
}

/// A meter fitted to `machine` two hours ago.
async fn fit(shop: &Shop, machine: &Machine, now: i64) -> Meter {
    let meter = Meter::factory()
        .with_channels(1)
        .recycle(shop)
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
    meter
}

fn witness(machine: &Machine, meter: &Meter) -> Witness {
    Witness {
        shop_id: machine.shop_id,
        machine_id: machine.id,
        channel_id: channel_of(meter.id, 1),
        profile_id: machine.profile_id,
        profile_validated: true,
    }
}

fn reading(machine: &Machine, meter: &Meter, ts_ms: i64) -> Reading {
    Reading {
        channel_id: channel_of(meter.id, 1),
        ts_ms,
        shop_id: machine.shop_id,
        machine_id: Some(machine.id),
        power_w: 2.0,
        voltage_v: Some(230.0),
        current_a: Some(0.01),
        relay_on: Some(true),
    }
}

/// Tells the live feed what the meter's poller would.
async fn publish(app: &Application, m: &Machine, p: &Meter, state: PollState, now: i64) {
    let live = ChannelLive {
        meter: p.id,
        shop: m.shop_id,
        account: p.account_id,
        machine: Some(m.id),
        state,
        gap_cause: (state == PollState::Gap).then_some(GapCause::MeterUnreachable),
        since_ms: now - 5 * MIN,
        ip: None,
        last_reading: Some(reading(m, p, now - 1_000)),
        tick_mono: 0,
        status: None,
    };
    let feed = app.resolve::<LiveFeed>().await;
    feed.update(channel_of(p.id, 1), || live, |_| {});
}

/// The shop's queries for the frame alone, as the page asks for it every 30 s.
async fn queries_of_a_reload(page: &AssertablePage) -> usize {
    let count = Arc::new(AtomicUsize::new(0));
    let seen = count.clone();
    db::listen(move |_| {
        seen.fetch_add(1, Ordering::SeqCst);
    });
    let before = count.load(Ordering::SeqCst);
    page.reload_only(&["frame"]).await.has("frame.machines");
    count.load(Ordering::SeqCst) - before
}

#[laravel::test]
async fn f011_as3_5_the_frame_lists_the_active_machines_washers_first(app: Application) {
    let p = pos().await;
    let now = clock(&app).await;
    machine(&p.shop, "Zed").await;
    machine(&p.shop, "Aqua").await;
    machine(&p.other_shop, "Elsewhere").await;
    let gone = machine(&p.shop, "Broken").await;
    update!(Machine::query().filter(Machine::id.eq(gone.id)) { active: false })
        .await
        .unwrap();

    let page = events(&app, &p.owner, &p.shop).await;
    assert_eq!(names(&page), ["Aqua", "Washer 1", "Zed", "Dryer 1"]);
    // How long a run has lasted is counted from the server's clock, not the browser's.
    page.equals("frame.server_now_ms", now)
        .equals("frame.machines.3.id", p.dryer.id)
        .equals("frame.machines.3.kind", "dryer")
        .equals("frame.machines.3.channel_id", json!(null))
        .equals("frame.machines.3.status", json!(null))
        .equals("frame.open_shift", json!(null));
}

/// Every state the side list can say, with the meter's live state known and not.
#[laravel::test]
async fn f011_as3_5_the_frame_says_what_the_status_page_says(app: Application) {
    let p = pos().await;
    let now = clock(&app).await;
    let mut meters = Vec::new();
    for name in [
        "A run", "B off", "C gap", "D out", "E done", "F still", "G new",
    ] {
        let m = machine(&p.shop, name).await;
        let meter = fit(&p.shop, &m, now).await;
        meters.push((m, meter));
    }
    let (m, meter) = &meters[0];
    Cycle::open(witness(m, meter), now - 32 * MIN)
        .await
        .unwrap();
    publish(&app, m, meter, PollState::Recording, now).await;
    publish(&app, &meters[1].0, &meters[1].1, PollState::RelayOff, now).await;
    publish(&app, &meters[2].0, &meters[2].1, PollState::Gap, now).await;
    update!(Meter::query().filter(Meter::id.eq(meters[3].1.id)) { enabled: false })
        .await
        .unwrap();
    for (i, ago) in [(4, 3 * MIN), (5, 40 * MIN)] {
        let (m, meter) = &meters[i];
        // An older cycle too, so the frame must pick the latest.
        for ended_ms in [now - ago - 60 * MIN, now - ago] {
            let started = ended_ms - 20 * MIN;
            Cycle::open(witness(m, meter), started).await.unwrap();
            let closing = CycleClosing {
                ended_ms,
                reason: None,
                energy_wh: 200.0,
                peak_w: 400.0,
            };
            Cycle::close(m.id, started, closing).await.unwrap();
        }
        publish(&app, m, meter, PollState::Recording, now).await;
    }

    let frame = events(&app, &p.owner, &p.shop).await;
    let status = app
        .get(format!("/shops/{}/status", p.shop.id))
        .acting_as(&p.owner)
        .await
        .assert_inertia();
    let said = |page: &AssertablePage, prop: &str| -> Vec<(String, Value)> {
        let machines = page.prop(prop).and_then(Value::as_array).unwrap();
        let fitted = machines.iter().filter(|m| {
            m["name"].as_str().is_some_and(|n| n.as_bytes()[1] == b' ') // one-letter names
        });
        fitted
            .map(|m| (m["name"].to_string(), m["status"].clone()))
            .collect()
    };
    let shown = said(&frame, "frame.machines");
    assert_eq!(shown, said(&status, "machines"));
    let codes: Vec<_> = shown.iter().map(|(_, s)| s["code"].clone()).collect();
    assert_eq!(
        codes,
        [
            "running",
            "switched_off",
            "offline",
            "disabled",
            "finished",
            "idle",
            "connecting"
        ]
    );
    assert_eq!(shown[0].1["since_ms"], now - 32 * MIN);
}

#[laravel::test]
async fn f011_as4_4_the_frame_has_the_open_shift_with_the_cash_it_should_hold(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let lines = ninety_five(&p).await;
    // The owner's sale goes into the attendant's drawer: 500.00 + 95.00.
    owner_sells(&app, &p, Some(&shift), None, &lines).await;

    events(&app, &p.owner, &p.shop)
        .await
        .equals("frame.open_shift.id", shift.id)
        .equals("frame.open_shift.attendant", "ana")
        .equals("frame.open_shift.opened_ms", shift.opened_ms)
        .equals("frame.open_shift.expected.minor", 59_500)
        .equals("frame.open_shift.expected.text", "₱595.00");
    events(&app, &p.owner, &p.other_shop)
        .await
        .equals("frame.open_shift", json!(null));
}

#[laravel::test]
async fn f011_as3_5_there_is_no_frame_without_an_owner_or_a_shop(app: Application) {
    let owner = User::factory().create().await.unwrap();
    app.get("/system")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("frame", json!(null));
    app.get("/login")
        .await
        .assert_inertia()
        .equals("frame", json!(null));
}

#[laravel::test]
async fn f011_as3_5_the_frame_can_be_asked_for_alone(app: Application) {
    let p = pos().await;
    clock(&app).await;
    let page = events(&app, &p.owner, &p.shop).await;
    page.has("events").has("banners");
    machine(&p.shop, "New").await;

    let again = page.reload_only(&["frame"]).await;
    assert_eq!(names(&again), ["New", "Washer 1", "Dryer 1"]);
    again.missing("events").missing("banners");
}

/// Ten machines ask the database no more often than two do.
#[laravel::test]
async fn f011_as3_5_the_frame_has_no_query_per_machine(app: Application) {
    let p = pos().await;
    let now = clock(&app).await;
    fit(&p.shop, &p.washer, now).await;
    fit(&p.shop, &p.dryer, now).await;
    let page = events(&app, &p.owner, &p.shop).await;
    let two = queries_of_a_reload(&page).await;

    for n in 2..10 {
        let m = machine(&p.shop, &format!("Washer {n}")).await;
        let meter = fit(&p.shop, &m, now).await;
        if n % 2 == 0 {
            publish(&app, &m, &meter, PollState::Recording, now).await;
        }
    }
    let ten = queries_of_a_reload(&page).await;
    assert!(two > 0, "the reload asked the database nothing");
    assert_eq!(ten, two, "queries for ten machines, then for two");
}
