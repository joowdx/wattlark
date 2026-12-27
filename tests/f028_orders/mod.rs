//! Orders in the owner's own queues (028): Ana's open shift in the shop of 021 with two queues more,
//! `Shoes` with Cleaning and Drying after its first step, and `Ironing` with only a first step.
#![allow(dead_code, unused_imports)]

pub use crate::f021_common as f021;

use std::cell::Cell;

use app::actions::catalogue_items::ItemChanges;
use app::actions::queue_names::NewStepName;
use app::actions::queues::{self, GoneStep, QueueForm};
use app::actions::{Made, void_requests};
use app::models::{CatalogueItem, OwnQueue, Queue, Sale, Shop};
use app::services::order_replay::{At, Thing, ThingNow};
use app::support::now_ms;
use f021::asking;
pub use f021::f018::f014;
use f021::f018::f014::*;
use f021::f018::{holds, line};
use f021::shoes::{Shoes, shoes};
use laravel::inertia::AssertablePage;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

pub struct Orders<'a> {
    pub app: &'a Application,
    pub f: Shoes,
    pub shoes: OwnQueue,
    pub ironing: OwnQueue,
    seq: Cell<i64>,
}

fn form(name: &str, steps: Vec<(Option<Uuid>, &str)>) -> QueueForm {
    let step = |(id, name): (Option<Uuid>, &str)| NewStepName {
        id,
        name: name.to_owned(),
    };
    QueueForm {
        name: name.to_owned(),
        steps: steps.into_iter().map(step).collect(),
    }
}

/// A queue of the shop of `kit` with `steps`, the first step first.
pub async fn queue(kit: &Kit, name: &str, steps: &[&str]) -> OwnQueue {
    let steps = steps.iter().map(|name| (None, *name)).collect();
    let made = queues::add(kit.pos.owner.id, &kit.pos.shop, &form(name, steps)).await;
    now(&made.unwrap()).await
}

/// `queue` with its steps as they are now.
pub async fn now(queue: &Queue) -> OwnQueue {
    OwnQueue::find(queue.shop_id, queue.id).await.unwrap()
}

/// The step of `queue` with `name`, also a removed one.
pub fn at(queue: &OwnQueue, name: &str) -> Uuid {
    let step = queue.steps.iter().find(|s| s.name == name);
    step.unwrap_or_else(|| panic!("no step {name}")).id
}

/// Saves the steps of `queue` as `steps`, a new one where there is no id; the others go with the number
/// of orders in `gone`.
pub async fn change(
    kit: &Kit,
    queue: &OwnQueue,
    steps: Vec<(Option<Uuid>, &str)>,
    gone: &[(Uuid, i64)],
) -> laravel::Result<OwnQueue> {
    let gone = gone.iter().map(|(id, orders)| GoneStep {
        id: *id,
        orders: *orders,
    });
    let gone: Vec<GoneStep> = gone.collect();
    let form = form(&queue.queue.name, steps);
    let revision = Shop::setup_revision(kit.pos.shop.id).await?;
    queues::change(kit.pos.owner.id, &queue.queue, &form, &gone, revision).await?;
    Ok(now(&queue.queue).await)
}

/// `line`, a part or an add-on, that goes to `queue`.
pub fn goes_to(line: Value, queue: &OwnQueue) -> Value {
    let mut line = asking(line, "no", "no", true);
    line["queue_id"] = json!(queue.queue.id);
    line
}

/// Single item `piece` of line `line`.
pub fn item(line: i64, piece: i64) -> Value {
    json!({ "line": line, "piece": piece })
}

pub fn load(kind: &str, no: i64) -> Value {
    json!({ "run": kind, "no": no })
}

/// `things` of `queue` go from the step `from` to `to`, or to Ready.
pub fn goes(queue: &OwnQueue, from: &str, to: &str, things: &[Value]) -> Value {
    let mut step = json!({
        "step": if to == "Ready" { "finished" } else { "started" },
        "queue_id": queue.queue.id,
        "from_step_id": at(queue, from),
        "things": things,
    });
    if to != "Ready" {
        step["to_step_id"] = json!(at(queue, to));
    }
    step
}

pub fn release(things: &[Value]) -> Value {
    json!({ "step": "released", "things": things })
}

pub fn release_because(things: &[Value], reason: &str) -> Value {
    json!({ "step": "released", "things": things, "reason": reason })
}

/// Takes back the entry `undoes`: all of it, or only `things`.
pub fn undo(undoes: Uuid, things: Option<&[Value]>) -> Value {
    let undoes = json!({ "id": undoes });
    let mut step = json!({ "step": "undo", "undoes": undoes, "reason": "By mistake" });
    if let Some(things) = things {
        step["things"] = json!(things);
    }
    step
}

impl<'a> Orders<'a> {
    pub async fn on(app: &'a Application) -> Self {
        let f = shoes(app).await;
        let shoes = queue(&f.kit, "Shoes", &["To do", "Cleaning", "Drying"]).await;
        let ironing = queue(&f.kit, "Ironing", &["To iron"]).await;
        Self {
            app,
            f,
            shoes,
            ironing,
            seq: Cell::new(1),
        }
    }

    pub fn kit(&self) -> &Kit {
        &self.f.kit
    }

    pub fn token(&self) -> &str {
        &self.f.ana.token
    }

    /// `pairs` of shoes in one line, in the queue Shoes.
    pub fn pairs(&self, pairs: i64) -> Value {
        goes_to(line(&self.f.sells.shoes, pairs, 25_000, &[]), &self.shoes)
    }

    pub fn irons(&self, irons: i64) -> Value {
        let ironing = line(&self.f.sells.ironing, irons, 5_000, &[]);
        goes_to(ironing, &self.ironing)
    }

    pub fn washes(&self, washes: i64) -> Value {
        line(&self.f.kit.pos.wash, washes, 6_000, &[])
    }

    pub fn dries(&self, dries: i64) -> Value {
        line(&self.f.kit.pos.dry, dries, 5_000, &[])
    }

    /// The next number of a record, and its time.
    pub fn next(&self) -> (i64, i64) {
        let seq = self.seq.get() + 1;
        self.seq.set(seq);
        (seq, self.f.from + seq * MINUTE)
    }

    /// Order `number` with `lines`, paid in cash or later. Gives the number of its record.
    pub async fn sold_as(&self, number: i64, lines: &[Value], later: bool) -> i64 {
        let (seq, _) = self.next();
        let mut sale = self.f.sale(seq, lines, None);
        sale["data"]["order_number"] = json!(number);
        if later {
            sale["data"]["payment"] = json!("later");
        }
        assert_eq!(outcomes(self.app, &[sale]).await, ["stored"]);
        seq
    }

    /// Order `number` with `lines`, paid in cash.
    pub async fn sold(&self, number: i64, lines: &[Value]) -> i64 {
        self.sold_as(number, lines, false).await
    }

    /// Adds `add_on`, at 50 pesos, to single item 1 of line 1 of the order of record `to`, on a tablet that waited.
    pub async fn adds(&self, to: i64, add_on: &CatalogueItem, queue: Option<&OwnQueue>) -> Sale {
        let mut taken = json!({ "line": 1, "piece": 1, "item_id": add_on.id, "quantity": 1,
                                "shown_minor": 5_000 });
        if let Some(queue) = queue {
            taken = goes_to(taken, queue);
        }
        let (seq, ms) = self.next();
        let sale = json!({ "payment": "later", "add_ons": [taken], "shift": { "key": key(1) },
                           "order": { "key": key(to) } });
        let record = self.f.ana.record(seq, "sale", ms, sale);
        assert_eq!(outcomes(self.app, &[record]).await, ["stored"]);
        let sales = Sale::query().order_by(Sale::ts_ms.desc());
        sales.first_or_fail().await.unwrap()
    }

    /// A wash can be sold with `add_ons` from now on.
    pub async fn offers(&self, add_ons: &[&CatalogueItem]) {
        let changes = ItemChanges {
            add_ons: Some(add_ons.iter().map(|i| i.id).collect()),
            ..ItemChanges::default()
        };
        f021::f018::change(self.kit(), &self.kit().pos.wash, changes).await;
    }

    /// The owner voids `sale`.
    pub async fn voids(&self, sale: &Sale) {
        let made = Made::at(now_ms());
        void_requests::request(&self.kit().pos.owner, sale, "Wrong item", None, &made)
            .await
            .unwrap();
    }

    /// `steps` on order `number` in one record that waited on the tablet: what became of it.
    pub async fn waited(&self, number: i64, steps: &[Value]) -> String {
        let (seq, ms) = self.next();
        let data = json!({ "order": { "id": order(number).await.order.id }, "steps": steps });
        let record = self.f.ana.record(seq, "queue", ms, data);
        outcomes(self.app, &[record]).await.remove(0)
    }

    /// The same, and it is stored: the last entry of the order.
    pub async fn marked(&self, number: i64, steps: &[Value]) -> Uuid {
        assert_eq!(self.waited(number, steps).await, "stored", "{steps:?}");
        order(number).await.entries.last().unwrap().id
    }

    /// `steps` while Ana waits for the answer: it is stored.
    pub async fn asked(&self, number: i64, steps: &[Value]) {
        let data = marks_now(&order(number).await, steps);
        stored(self.app, self.token(), "queue", data).await;
        self.app.travel(1.minutes());
    }

    /// The same, refused with `code`.
    pub async fn refused(&self, number: i64, steps: &[Value], code: &str) -> Value {
        let data = marks_now(&order(number).await, steps);
        refused(self.app, self.token(), "queue", data, code).await
    }

    /// The owner sends `steps` on the web: the page after it.
    pub async fn owner(&self, number: i64, steps: &[Value]) -> AssertablePage {
        let state = order(number).await;
        let body = json!({
            "submit_key": laravel::str::random(32),
            "after": state.entries.last().map(|e| e.id),
            "steps": steps,
        });
        let request = self
            .app
            .post(format!("/orders/{}/steps", state.order.id))
            .acting_as(&self.f.kit.pos.owner)
            .from(&self.f.kit.pos.path("/queue"))
            .json(&body);
        request.follow_redirects().await.assert_inertia()
    }

    pub async fn page(&self) -> AssertablePage {
        owner_page(self.app, &self.f.kit, "queue")
            .await
            .assert_inertia()
    }

    /// Order `number` among `prop` of the page Queue.
    pub async fn row(&self, prop: &str, number: i64) -> Option<Value> {
        let page = self.page().await;
        let rows = page.prop(prop).unwrap().as_array().unwrap();
        rows.iter().find(|row| row["number"] == number).cloned()
    }

    /// The step of each single item of order `number` in `queue`: its name, or `out`.
    pub async fn steps_in(&self, queue: &OwnQueue, number: i64) -> Vec<String> {
        let state = order(number).await;
        let part = state.now.queues.iter().find(|p| p.queue == queue.queue.id);
        let step = |thing: &ThingNow| match (thing.released, thing.at) {
            (Some(_), _) => "out".to_owned(),
            (None, At::Ready) => "Ready".to_owned(),
            (None, At::Step(id)) => {
                let steps = state.sold.queues.iter().flat_map(|q| &q.steps);
                let mut named = steps.filter(|s| s.id == id);
                named.next().unwrap().name.clone()
            }
        };
        part.unwrap().things.iter().map(step).collect()
    }

    /// How many things of order `number` are still in the shop.
    pub async fn left(&self, number: i64) -> usize {
        order(number).await.now.left().len()
    }
}
