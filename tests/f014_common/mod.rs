//! The 014 fixture: the 003 shop with a second washer and dryer and a clock the test moves. The
//! owner sells and marks steps through the web, as the Queue page does.
#![allow(dead_code)]

#[path = "../f003_common/mod.rs"]
pub mod f003;
pub mod money;

use app::support::fake::channel_of;
use std::sync::Arc;

use app::actions::Made;
use app::actions::places::Place;
use app::actions::sale_payments::NewPayment;
use app::actions::sales::{self, NewLine, NewSale};
use app::models::{
    ApplianceProfile, Cycle, CycleClosing, Machine, MachineKind, Meter, Order, QueueEntry, Sale,
    Shop, Witness,
};
use app::services::order_replay::{Run, Stage};
use app::services::order_states::{self, OrderState};
use app::services::{Clock, queue_ledger};
use app::support::fake::ManualClock;
use app::support::now_ms;
use f003::ledger::audit_catalogue;
use f003::{Pos, pos};
use laravel::inertia::AssertablePage;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

pub const SEC: i64 = 1_000;
pub const MIN: i64 = 60 * SEC;

pub struct Floor<'a> {
    pub app: &'a Application,
    pub p: Pos,
    pub clock: Arc<ManualClock>,
    pub washer2: Machine,
    pub dryer2: Machine,
}

pub async fn machine(shop: &Shop, name: &'static str, kind: MachineKind) -> Machine {
    Machine::factory()
        .recycle(shop)
        .state(move |m, _| match kind {
            MachineKind::Washer => m.name(name),
            MachineKind::Dryer => m
                .name(name)
                .kind(kind)
                .profile_id(ApplianceProfile::shipped_id("general-dryer", 1)),
        })
        .create()
        .await
        .unwrap()
}

pub async fn floor(app: &Application) -> Floor<'_> {
    let clock = Arc::new(ManualClock::new(now_ms()));
    app.swap_as(clock.clone() as Arc<dyn Clock>);
    let p = pos().await;
    audit_catalogue(&p.owner, &p.shop).await;
    Floor {
        app,
        washer2: machine(&p.shop, "Washer 2", MachineKind::Washer).await,
        dryer2: machine(&p.shop, "Dryer 2", MachineKind::Dryer).await,
        clock,
        p,
    }
}

pub fn wash(no: i64) -> Value {
    json!({ "kind": "washer", "no": no })
}

pub fn dry(no: i64) -> Value {
    json!({ "kind": "dryer", "no": no })
}

pub fn run(kind: MachineKind, no: i64) -> Run {
    Run { kind, no }
}

pub fn put_in(run: Value, machine: &Machine) -> Value {
    json!({ "step": "put_in", "run": run, "machine_id": machine.id })
}

/// `step` with an answer about the order in the machine.
pub fn answered(mut step: Value, others: &str) -> Value {
    step["others"] = json!(others);
    step
}

pub fn step(name: &str) -> Value {
    json!({ "step": name })
}

pub fn on(name: &str, run: Value) -> Value {
    json!({ "step": name, "run": run })
}

pub fn because(mut step: Value, reason: &str) -> Value {
    step["reason"] = json!(reason);
    step
}

impl Floor<'_> {
    pub fn now(&self) -> i64 {
        self.clock.wall_ms()
    }

    pub fn wait(&self, ms: i64) {
        self.clock.advance(ms);
    }

    pub fn new_sale(&self, washes: i64, dries: i64, name: Option<&str>) -> NewSale {
        let line = |item, quantity, shown_minor| NewLine {
            item_id: item,
            quantity,
            shown_minor,
            parts: Vec::new(),
            asked: None,
            taken: Default::default(),
            add_ons: Vec::new(),
        };
        let lines = [
            line(self.p.wash.id, washes, 6_000),
            line(self.p.dry.id, dries, 5_000),
        ];
        NewSale {
            submit_key: laravel::str::random(32),
            payment: NewPayment::Cash,
            lines: lines.into_iter().filter(|l| l.quantity > 0).collect(),
            order_number: None,
            name: name.map(str::to_owned),
        }
    }

    /// The owner sells `washes` and `dries` now, and a second passes.
    pub async fn sell(&self, washes: i64, dries: i64, name: Option<&str>) -> Order {
        let place = Place::Shown {
            shop: self.p.shop.id,
            shift: None,
        };
        let new = self.new_sale(washes, dries, name);
        let made = Made::at(self.now());
        let sale = sales::record(&self.p.owner, place, new, None, &made)
            .await
            .unwrap();
        self.wait(SEC);
        Order::of_sale(sale.id).await.unwrap().unwrap()
    }

    pub async fn sale(&self, order: &Order) -> Sale {
        Sale::find_or_fail(order.sale_id).await.unwrap()
    }

    pub async fn state(&self, order: &Order) -> OrderState {
        let mut states = order_states::of(vec![order.clone()]).await.unwrap();
        states.remove(0)
    }

    pub async fn stage(&self, order: &Order) -> Stage {
        self.state(order).await.now.stage
    }

    pub async fn last_entry(&self, order: &Order) -> Option<Uuid> {
        self.state(order).await.entries.last().map(|e| e.id)
    }

    /// Posts `steps` as the Queue page does; returns the page it lands on, errors and all.
    pub async fn post(&self, order: &Order, body: Value) -> AssertablePage {
        self.app
            .post(format!("/orders/{}/steps", order.id))
            .acting_as(&self.p.owner)
            .from(&self.p.path("/queue"))
            .json(&body)
            .follow_redirects()
            .await
            .assert_inertia()
    }

    /// Marks `steps` on the order as it is now, and a second passes.
    pub async fn mark(&self, order: &Order, steps: &[Value]) -> AssertablePage {
        let body = json!({
            "submit_key": laravel::str::random(32),
            "after": self.last_entry(order).await,
            "steps": steps,
        });
        let page = self.post(order, body).await;
        self.wait(SEC);
        page
    }

    /// The same, and it must be saved.
    pub async fn marked(&self, order: &Order, steps: &[Value]) -> AssertablePage {
        let page = self.mark(order, steps).await;
        page.equals("errors", json!({}));
        page
    }

    /// The last step of `order` taken back.
    pub async fn undone(&self, order: &Order, reason: Option<&str>) -> AssertablePage {
        let undoes = self.state(order).await.now.laundry.unwrap().undoes_next;
        self.mark(
            order,
            &[json!({ "step": "undo", "undoes": undoes, "reason": reason })],
        )
        .await
    }

    pub async fn page(&self) -> AssertablePage {
        self.app
            .get(self.p.path("/queue"))
            .acting_as(&self.p.owner)
            .await
            .assert_inertia()
    }

    /// A cycle of `machine` that starts now.
    pub async fn starts(&self, machine: &Machine) -> i64 {
        let meter = Meter::factory()
            .with_channels(1)
            .recycle(&self.p.shop)
            .create()
            .await
            .unwrap();
        let witness = Witness {
            shop_id: machine.shop_id,
            machine_id: machine.id,
            channel_id: channel_of(meter.id, 1),
            profile_id: machine.profile_id,
            profile_validated: true,
        };
        let started = self.now();
        Cycle::open(witness, started).await.unwrap();
        started
    }

    /// The cycle that started at `started` ends now.
    pub async fn ends(&self, machine: &Machine, started: i64) {
        let closing = CycleClosing {
            ended_ms: self.now(),
            reason: None,
            energy_wh: 100.0,
            peak_w: 300.0,
        };
        Cycle::close(machine.id, started, closing).await.unwrap();
    }
}

pub async fn entries(order: &Order) -> Vec<QueueEntry> {
    QueueEntry::query()
        .filter(QueueEntry::order_id.eq(order.id))
        .order_by(QueueEntry::ts_ms.asc())
        .order_by(QueueEntry::position.asc())
        .get()
        .await
        .unwrap()
}

pub async fn assert_history_agrees() {
    assert_eq!(queue_ledger::check().await.unwrap(), None);
}
