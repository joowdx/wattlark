//! US8 `GET /machine-states` (AS8-5, AS8-6, AS8-10, AS8-11): the app learns which machines are
//! running and nothing else, and its repeated read does not keep a session alive.

#[path = "f010_common/mod.rs"]
mod common;

use app::support::fake::channel_of;
use std::sync::Arc;

use app::models::{
    Cycle, CycleClosing, Fitting, GapCause, IDLE_LIMIT_MS, Machine, Meter, Phone, PhoneSession,
    Reading, ServerRun, Witness,
};
use app::services::{ChannelLive, Clock, LiveFeed, PollState};
use app::support::fake::ManualClock;
use app::support::now_ms;
use common::{APP, Kit, api_get, kit};
use laravel::db;
use laravel::model::{create, update};
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const MIN: i64 = 60_000;

/// The kit with a meter on "Washer 1"; "Dryer 1" has none.
struct Floor {
    kit: Kit,
    meter: Meter,
    token: String,
    now: i64,
}

async fn floor(app: &Application) -> Floor {
    let now = now_ms();
    app.swap_as(Arc::new(ManualClock::new(now)) as Arc<dyn Clock>);
    let kit = kit().await;
    let shop = &kit.pos.shop;
    let meter = Meter::factory()
        .with_channels(1)
        .recycle(shop)
        .create()
        .await
        .unwrap();
    create!(Fitting {
        shop_id: shop.id,
        machine_id: kit.pos.washer.id,
        channel_id: channel_of(meter.id, 1),
        from_ms: now - 120 * MIN,
    })
    .await
    .unwrap();
    let token = kit.session(&kit.pos.ana).await;
    Floor {
        kit,
        meter,
        token,
        now,
    }
}

impl Floor {
    async fn meter_is(&self, app: &Application, state: PollState, gap_cause: Option<GapCause>) {
        let live = ChannelLive {
            meter: self.meter.id,
            shop: self.kit.pos.shop.id,
            account: self.meter.account_id,
            machine: Some(self.kit.pos.washer.id),
            state,
            gap_cause,
            since_ms: self.now - 60 * MIN,
            ip: None,
            last_reading: Some(Reading {
                channel_id: channel_of(self.meter.id, 1),
                ts_ms: self.now - 1_000,
                shop_id: self.kit.pos.shop.id,
                machine_id: Some(self.kit.pos.washer.id),
                power_w: 300.0,
                voltage_v: Some(230.0),
                current_a: Some(1.4),
                relay_on: Some(true),
            }),
            tick_mono: 0,
            status: None,
        };
        let feed = app.resolve::<LiveFeed>().await;
        feed.update(channel_of(self.meter.id, 1), || live, |_| {});
    }

    /// A cycle that began 20 minutes ago; returns its start.
    async fn open_cycle(&self) -> i64 {
        let started = self.now - 20 * MIN;
        let washer = &self.kit.pos.washer;
        let witness = Witness {
            shop_id: washer.shop_id,
            machine_id: washer.id,
            channel_id: channel_of(self.meter.id, 1),
            profile_id: washer.profile_id,
            profile_validated: true,
        };
        Cycle::open(witness, started).await.unwrap();
        started
    }

    async fn running(&self, app: &Application, machine: Uuid) -> bool {
        let response = api_get(app, "/machine-states", &self.token).await;
        response.assert_status(200);
        states(&response.json())
            .into_iter()
            .find(|(id, _)| *id == machine.to_string())
            .unwrap_or_else(|| panic!("the machine is not listed"))
            .1
    }

    async fn washer_runs(&self, app: &Application) -> bool {
        self.running(app, self.kit.pos.washer.id).await
    }
}

fn states(body: &Value) -> Vec<(String, bool)> {
    body["machines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| {
            (
                m["id"].as_str().unwrap().to_owned(),
                m["running"].as_bool().unwrap(),
            )
        })
        .collect()
}

#[laravel::test]
async fn f010_as8_5_a_machine_in_a_cycle_is_running(app: Application) {
    let f = floor(&app).await;
    f.meter_is(&app, PollState::Recording, None).await;
    f.open_cycle().await;

    assert!(f.washer_runs(&app).await);
    assert!(!f.running(&app, f.kit.pos.dryer.id).await);
}

#[laravel::test]
async fn f010_as8_6_an_idle_or_finished_machine_is_not_running(app: Application) {
    let f = floor(&app).await;
    f.meter_is(&app, PollState::Recording, None).await;
    assert!(!f.washer_runs(&app).await, "idle");

    let started = f.open_cycle().await;
    let closing = CycleClosing {
        ended_ms: f.now - 2 * MIN,
        reason: None,
        energy_wh: 120.0,
        peak_w: 400.0,
    };
    Cycle::close(f.kit.pos.washer.id, started, closing)
        .await
        .unwrap();
    assert!(!f.washer_runs(&app).await, "finished");
}

#[laravel::test]
async fn f010_as8_6_a_machine_whose_meter_says_nothing_is_not_running(app: Application) {
    let f = floor(&app).await;
    f.open_cycle().await;
    for (state, cause) in [
        (PollState::Gap, Some(GapCause::MeterUnreachable)),
        (PollState::Gap, Some(GapCause::ServerStopped)),
        (PollState::RelayOff, None),
    ] {
        f.meter_is(&app, state, cause).await;
        assert!(!f.washer_runs(&app).await, "{state:?} {cause:?}");
    }

    update!(Meter::query().filter(Meter::id.eq(f.meter.id)) { enabled: false })
        .await
        .unwrap();
    f.meter_is(&app, PollState::Disabled, None).await;
    assert!(!f.washer_runs(&app).await, "disabled");
}

#[laravel::test]
async fn f010_as8_6_a_machine_not_read_since_the_server_started_is_not_running(app: Application) {
    let f = floor(&app).await;
    f.open_cycle().await;
    f.meter_is(&app, PollState::Recording, None).await;
    ServerRun::start(f.now).await.unwrap();
    assert!(!f.washer_runs(&app).await);
}

#[laravel::test]
async fn f010_as8_10_watching_the_machines_does_not_count_as_use(app: Application) {
    let f = floor(&app).await;
    let nearly = now_ms() - IDLE_LIMIT_MS + 5 * MIN;
    last_active(nearly).await;

    for _ in 0..3 {
        f.washer_runs(&app).await;
    }
    let session = PhoneSession::by_token(&f.token).await.unwrap().unwrap();
    assert_eq!(session.last_active_ms, nearly);
    let phone = Phone::find_or_fail(f.kit.phone.id).await.unwrap();
    assert_eq!(phone.last_seen_ms, f.kit.phone.last_seen_ms);

    // Changed by 013: the session itself no longer ends by time.
    last_active(now_ms() - IDLE_LIMIT_MS - 1).await;
    api_get(&app, "/machine-states", &f.token)
        .await
        .assert_status(200);
}

#[laravel::test]
async fn f010_as8_11_only_running_or_not_is_sent_for_the_shops_active_machines(app: Application) {
    let f = floor(&app).await;
    f.meter_is(&app, PollState::Gap, Some(GapCause::MeterUnreachable))
        .await;
    let pos = &f.kit.pos;
    for (shop, active) in [(&pos.shop, false), (&pos.other_shop, true)] {
        Machine::factory()
            .recycle(shop)
            .state(move |m, _| m.name("Elsewhere").active(active))
            .create()
            .await
            .unwrap();
    }

    let response = api_get(&app, "/machine-states", &f.token).await;
    response.assert_status(200);
    response.assert_exact_json(json!({ "machines": [
        { "id": pos.washer.id, "running": false },
        { "id": pos.dryer.id, "running": false },
    ] }));
}

#[laravel::test]
async fn f010_as8_11_only_a_signed_in_attendant_may_ask(app: Application) {
    let f = floor(&app).await;
    let response = app
        .get("/api/attendant/v1/machine-states")
        .header("x-wattlark-app", APP)
        .await;
    response.assert_status(401);
    response.assert_json_path("code", json!("no_session"));

    app.get("/api/attendant/v1/machine-states")
        .header("x-wattlark-app", APP)
        .acting_as(&f.kit.pos.owner)
        .await
        .assert_status(403);
}

async fn last_active(ms: i64) {
    db::query!("UPDATE phone_sessions SET last_active_ms = {ms}")
        .update()
        .await
        .unwrap();
}
