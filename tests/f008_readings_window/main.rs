//! Spec 008: a machine's readings window from the address, its refusals (FR-003), the step links
//! (US2), live windows (US5), read-only (FR-015) and a 12-hour window's speed (SC-001).
mod polish;
mod us1;
mod us2;
mod us5;

use app::support::fake::channel_of;
use std::sync::Arc;

use app::models::{Cycle, CycleClosing, Fitting, Machine, Meter, Reading, Shop, User, Witness};
use app::services::Clock;
use app::support::fake::ManualClock;
use app::support::shop_time;
use laravel::inertia::AssertablePage;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

const ZONE: &str = "Asia/Manila";
const HOUR: i64 = 3_600_000;

struct Fixture {
    owner: User,
    shop: Shop,
    machine: Machine,
    meter: Meter,
    now: i64,
    clock: Arc<ManualClock>,
}

/// An owner and a shop at UTC+8 with "Washer 1" and its meter, at 10:00 local on 2026-12-05.
async fn fixture(app: &Application) -> Fixture {
    let now = local("2026-12-05T10:00");
    let clock = Arc::new(ManualClock::new(now));
    app.swap_as(clock.clone() as Arc<dyn Clock>);
    let owner = User::factory().create().await.unwrap();
    let shop = Shop::factory()
        .state(|s, _| s.time_zone(ZONE.to_owned()))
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
        .create()
        .await
        .unwrap();
    create!(Fitting {
        shop_id: shop.id,
        machine_id: machine.id,
        channel_id: channel_of(meter.id, 1),
        from_ms: now - 30 * 86_400_000,
    })
    .await
    .unwrap();
    Fixture {
        owner,
        shop,
        machine,
        meter,
        now,
        clock,
    }
}

/// `YYYY-MM-DDTHH:MM[:SS]` in the shop's zone, as ms.
fn local(text: &str) -> i64 {
    shop_time::local_ms(text, ZONE).unwrap()
}

impl Fixture {
    fn path(&self, query: &str) -> String {
        format!(
            "/shops/{}/machines/{}/readings{query}",
            self.shop.id, self.machine.id
        )
    }

    async fn open(&self, app: &Application, query: &str) -> AssertablePage {
        app.get(self.path(query))
            .acting_as(&self.owner)
            .await
            .assert_ok()
            .assert_inertia()
    }

    /// A refused query: 400, the default window, and `field`'s message.
    async fn refused(&self, app: &Application, query: &str, field: &str, message: &str) {
        let page = app
            .get(self.path(query))
            .acting_as(&self.owner)
            .await
            .assert_status(400)
            .assert_inertia();
        page.equals(&format!("fields.{field}"), message)
            .equals("window.live", true)
            .equals("window.to_ms", self.now)
            .equals("window.from_ms", self.now - HOUR);
    }

    /// One reading every `step_ms` in `[from, to)` at `watts`.
    async fn record(&self, from: i64, to: i64, step_ms: i64, watts: f64) {
        for ts_ms in (from..to).step_by(step_ms as usize) {
            Reading {
                channel_id: channel_of(self.meter.id, 1),
                ts_ms,
                shop_id: self.shop.id,
                machine_id: Some(self.machine.id),
                power_w: watts,
                voltage_v: Some(230.0),
                current_a: Some(0.4),
                relay_on: Some(true),
            }
            .record()
            .await
            .unwrap();
        }
    }

    /// A closed cycle `[started_ms, ended_ms)`.
    async fn cycle(&self, started_ms: i64, ended_ms: i64) -> Cycle {
        let witness = Witness {
            shop_id: self.shop.id,
            machine_id: self.machine.id,
            channel_id: channel_of(self.meter.id, 1),
            profile_id: self.machine.profile_id,
            profile_validated: true,
        };
        Cycle::open(witness, started_ms).await.unwrap();
        let closing = CycleClosing {
            ended_ms,
            reason: None,
            energy_wh: 120.0,
            peak_w: 480.0,
        };
        Cycle::close(self.machine.id, started_ms, closing)
            .await
            .unwrap();
        Cycle::find_started(self.machine.id, started_ms)
            .await
            .unwrap()
            .unwrap()
    }
}

fn ms(page: &AssertablePage, path: &str) -> i64 {
    prop(page, path)
        .as_i64()
        .unwrap_or_else(|| panic!("{path} is not ms"))
}

fn prop(page: &AssertablePage, path: &str) -> Value {
    page.prop(path).cloned().unwrap_or(Value::Null)
}
