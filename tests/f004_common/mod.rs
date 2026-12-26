//! What the 004 tests share: the 003 shop (`ana`, `ben`, Wash, Dry, Detergent) with Washer 1,
//! Washer 2 and Dryer 1, each on its own meter with a validated profile, and a manual clock.
//! Times are shop-local `HH:MM` on 1 December 2026, or full `YYYY-MM-DDTHH:MM`.
#![allow(dead_code)]

pub mod witness;

use app::support::fake::channel_of;
use std::sync::Arc;

use app::models::{
    ApplianceProfile, CatalogueItem, Fitting, LineSpec, Machine, MachineKind, Meter, Outcome, Sale,
    Shift, User, VoidDecision, VoidRequest,
};
use app::services::Clock;
use app::support::fake::ManualClock;
use app::support::shop_time;
use laravel::db;
use laravel::inertia::AssertablePage;
use laravel::model::create;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::f003_common::queue::put_in;
use crate::f003_common::{Pos, pos};

pub struct Kit {
    pub p: Pos,
    pub clock: ManualClock,
    pub washer1: Machine,
    pub washer2: Machine,
    pub dryer1: Machine,
    /// The meter first assigned to each machine, in the order above.
    pub meters: [Meter; 3],
}

pub const DAY: &str = "2026-12-01";

/// The kit, with the clock at 20:00 on the first day.
pub async fn kit(app: &Application) -> Kit {
    let p = pos().await;
    let clock =
        ManualClock::new(shop_time::local_ms(&format!("{DAY}T20:00"), &p.shop.time_zone).unwrap());
    app.swap_as(Arc::new(clock.clone()) as Arc<dyn Clock>);
    let validated = |m: &Machine, key: &str, version: i64| {
        let (id, profile) = (m.id, ApplianceProfile::shipped_id(key, version));
        async move {
            db::query!("UPDATE machines SET profile_id = {profile} WHERE id = {id}")
                .update()
                .await
                .unwrap();
            Machine::find(id).await.unwrap().unwrap()
        }
    };
    let washer1 = validated(&p.washer, "lg-front-loader", 2).await;
    let dryer1 = validated(&p.dryer, "bench-dryer", 1).await;
    let washer2 = Machine::factory()
        .recycle(&p.shop)
        .state(|m, _| {
            m.name("Washer 2")
                .kind(MachineKind::Washer)
                .profile_id(ApplianceProfile::shipped_id("lg-front-loader", 2))
        })
        .create()
        .await
        .unwrap();
    let since = clock.wall_ms() - 30 * 86_400_000;
    let mut meters = Vec::new();
    for m in [&washer1, &washer2, &dryer1] {
        let meter = Meter::factory()
            .with_channels(1)
            .recycle(&p.shop)
            .create()
            .await
            .unwrap();
        assign(m, &meter, since).await;
        meters.push(meter);
    }
    Kit {
        meters: meters.try_into().unwrap_or_else(|_| unreachable!()),
        p,
        clock,
        washer1,
        washer2,
        dryer1,
    }
}

pub async fn assign(m: &Machine, meter: &Meter, from_ms: i64) {
    create!(Fitting {
        shop_id: m.shop_id,
        machine_id: m.id,
        channel_id: channel_of(meter.id, 1),
        from_ms,
    })
    .await
    .unwrap();
}

impl Kit {
    /// `text` in the shop's zone, in epoch ms; a bare `HH:MM` is on [`DAY`].
    pub fn at(&self, text: &str) -> i64 {
        let full = if text.contains('T') {
            text.to_owned()
        } else {
            format!("{DAY}T{text}")
        };
        shop_time::local_ms(&full, &self.p.shop.time_zone).expect("a local time")
    }

    pub fn set_clock(&self, text: &str) {
        self.clock.advance(self.at(text) - self.clock.wall_ms());
    }

    pub fn meter_of(&self, m: &Machine) -> &Meter {
        let i = [&self.washer1, &self.washer2, &self.dryer1]
            .iter()
            .position(|x| x.id == m.id)
            .expect("a kit machine");
        &self.meters[i]
    }

    /// `user` opens a shift at `opened`; sell into it, then [`Self::close`] it.
    pub async fn shift(&self, user: &User, opened: &str) -> Shift {
        open_shift(self.p.shop.id, user, self.at(opened)).await
    }

    pub async fn close(&self, shift: &Shift, at: &str) -> Shift {
        close_shift(shift, self.at(at)).await
    }

    fn item(&self, m: &Machine) -> &CatalogueItem {
        match m.kind {
            MachineKind::Washer => &self.p.wash,
            MachineKind::Dryer => &self.p.dry,
        }
    }

    /// A sale of `quantity` of the machine's item (Wash or Dry) naming `m`, at `at`.
    pub async fn sell(&self, shift: &Shift, m: &Machine, quantity: i64, at: &str) -> Sale {
        let item = self.item(m);
        sale(shift, item, Some(m.id), quantity, self.at(at)).await
    }

    /// A Detergent sale, which names no machine.
    pub async fn sell_other(&self, shift: &Shift, at: &str) -> Sale {
        sale(shift, &self.p.detergent, None, 1, self.at(at)).await
    }

    /// A void request on `sale` at `at`, decided `outcome` at `decided` when given.
    pub async fn void(&self, sale: &Sale, outcome: Option<(Outcome, &str)>, at: &str) {
        let request = create!(VoidRequest {
            shop_id: sale.shop_id,
            sale_id: sale.id,
            reason: "wrong item".to_owned(),
            requested_by: sale.recorded_by,
            ts_ms: self.at(at),
            arrived_ms: self.at(at),
            time_certain: true,
        })
        .await
        .unwrap();
        if let Some((outcome, decided)) = outcome {
            create!(VoidDecision {
                shop_id: sale.shop_id,
                request_id: request.id,
                outcome,
                decided_by: self.p.owner.id,
                ts_ms: self.at(decided),
            })
            .await
            .unwrap();
        }
    }

    /// The owner's page at `url`.
    pub async fn page(&self, app: &Application, url: &str) -> AssertablePage {
        app.get(url).acting_as(&self.p.owner).await.assert_inertia()
    }

    pub fn shift_url(shift: &Shift) -> String {
        format!("/shifts/{}/reconciliation", shift.id)
    }
}

pub async fn open_shift(shop: Uuid, user: &User, opened_ms: i64) -> Shift {
    create!(Shift {
        shop_id: shop,
        opened_by: user.id,
        opened_ms,
        opened_arrived_ms: opened_ms,
        opened_certain: true,
        float_minor: 0,
    })
    .await
    .unwrap()
}

pub async fn close_shift(shift: &Shift, closed_ms: i64) -> Shift {
    let (id, by) = (shift.id, shift.opened_by);
    db::query!(
        "UPDATE shifts SET closed_ms = {closed_ms}, closed_arrived_ms = {closed_ms},
                closed_certain = 1, closed_by = {by}, counted_minor = 0,
                expected_minor = 0 WHERE id = {id}"
    )
    .update()
    .await
    .unwrap();
    Shift::find(id).await.unwrap().unwrap()
}

/// A sale of `quantity` of `item`, all put in `machine` when it was sold.
pub async fn sale(
    shift: &Shift,
    item: &CatalogueItem,
    machine: Option<Uuid>,
    quantity: i64,
    ts_ms: i64,
) -> Sale {
    let line = LineSpec {
        item_id: item.id,
        item_name: item.name.clone(),
        item_kind: item.kind,
        quantity,
        unit_price_minor: 6_000,
    };
    let (shop, shift_id, by) = (shift.shop_id, shift.id, shift.opened_by);
    let sale = Sale::factory()
        .state(move |s, _| {
            s.shop_id(shop)
                .shift_id(shift_id)
                .recorded_by(by)
                .ts_ms(ts_ms)
                .arrived_ms(ts_ms)
        })
        .lines(vec![line])
        .create()
        .await
        .unwrap();
    if let Some(machine) = machine.filter(|_| item.kind.machine().is_some()) {
        put_in(&sale, machine, ts_ms).await;
    }
    sale
}

/// The machine rows of a reconciliation page.
pub fn rows(page: &AssertablePage) -> Vec<Value> {
    page.prop("rows")
        .and_then(Value::as_array)
        .cloned()
        .expect("rows")
}

/// The row of the machine named `name`.
pub fn row(page: &AssertablePage, name: &str) -> Value {
    rows(page)
        .into_iter()
        .find(|r| r["machine"]["name"] == name)
        .unwrap_or_else(|| panic!("no row for {name}"))
}
