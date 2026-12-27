//! 021 US4: a tracked service goes from To do to Released, alone or beside the laundry of its sale.

use crate::f014_examples;
use crate::f021_common;

use app::actions::catalogue_items::ItemChanges;
use app::models::{Order, QueueStep, Sale};
use app::services::order_replay::{At, OrderNow, Stage, replay};
use app::services::order_states::OrderState;
use f014_examples::{Examples, pieces, sold as of_example, steps};
use f021_common::asking;
use f021_common::f018::f014::*;
use f021_common::f018::{change, holds, line};
use f021_common::shoes::{Shoes, shoes};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// The shop with Ana's shift, and one Shoe cleaning that is tracked.
struct Tracked {
    f: Shoes,
}

impl Tracked {
    async fn on(app: &Application) -> Self {
        Self {
            f: shoes(app).await,
        }
    }

    fn cleaning(&self) -> Value {
        asking(line(&self.f.sells.shoes, 1, 25_000, &[]), "no", "no", true)
    }

    fn wash(&self) -> Value {
        line(&self.f.kit.pos.wash, 1, 6_000, &[])
    }

    /// Record `seq`, a sale of `lines` with the order number `number` or none.
    fn sale(&self, seq: i64, lines: &[Value], number: Option<i64>) -> Value {
        let mut record = self.f.sale(seq, lines, None);
        if let Some(number) = number {
            record["data"]["order_number"] = json!(number);
        }
        record
    }

    /// Record `seq`, `steps` on the order of record 2, marked `seq` minutes after the shift began.
    fn marks(&self, seq: i64, steps: &[Value]) -> Value {
        let at = self.at(seq);
        self.f.ana.record(seq, "queue", at, marks(2, steps))
    }

    fn at(&self, seq: i64) -> i64 {
        self.f.from + seq * MINUTE
    }

    /// Sends `records`, and every one is stored.
    async fn sent(&self, app: &Application, records: &[Value]) {
        let stored = vec!["stored"; records.len()];
        assert_eq!(outcomes(app, records).await, stored);
    }

    /// Record 2: a sale of `lines` with order 1.
    async fn sold(app: &Application, lines: impl Fn(&Self) -> Vec<Value>) -> Self {
        let t = Self::on(app).await;
        t.sent(app, &[t.sale(2, &lines(&t), Some(1))]).await;
        t
    }

    /// The refusal of `steps` marked on order 1 as it is now.
    async fn refused(&self, app: &Application, steps: &[Value], code: &str) {
        let data = marks_now(&order(1).await, steps);
        refused(app, &self.f.ana.token, "queue", data, code).await;
    }
}

fn undo(seq: i64) -> Value {
    json!({ "step": "undo", "undoes": { "key": key(seq) } })
}

fn stages(state: &OrderState) -> (Option<Stage>, Option<Stage>) {
    let laundry = state.now.laundry.as_ref().map(|part| part.stage);
    (laundry, services(&state.now))
}

/// How far the services are, in the one queue the shop started with.
fn services(now: &OrderNow) -> Option<Stage> {
    let part = now.queues.first()?;
    Some(match part.at {
        None => Stage::Released,
        Some(At::Ready) => Stage::Ready,
        Some(At::Step(_)) if part.things.iter().any(|t| t.is_first) => Stage::ToDo,
        Some(At::Step(_)) => Stage::InProgress,
    })
}

async fn row(app: &Application, t: &Tracked, at: usize) -> Value {
    let page = owner_page(app, &t.f.kit, "queue").await.assert_inertia();
    page.prop("orders").unwrap()[at].clone()
}

#[laravel::test]
async fn f021_as4_1_a_sale_of_services_alone_makes_one_order_with_a_number(app: Application) {
    let ironing = |t: &Tracked| line(&t.f.sells.ironing, 2, 5_000, &[]);
    let t = Tracked::sold(&app, |t| vec![t.cleaning(), ironing(t)]).await;
    assert_eq!(Order::query().count().await.unwrap(), 1);
    let state = order(1).await;
    assert_eq!(stages(&state), (None, Some(Stage::ToDo)));
    assert_eq!(state.now.stage, Stage::ToDo, "never To fold");
    let row = row(&app, &t, 0).await;
    assert_eq!(row["number"], 1);
    assert_eq!(row["laundry"], Value::Null);
    assert_eq!(row["queues"][0]["things"][0]["step_name"], "To do");
    assert_eq!(row["queues"][0]["since_ms"], t.at(2));
    assert_eq!(row["runs"], json!([]));
    let tracked: Vec<_> = row["items"].as_array().unwrap().iter().collect();
    assert_eq!(tracked[0]["tracked"], true);
    assert_eq!(tracked[1]["tracked"], false);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f021_as4_1_a_sale_with_a_tracked_service_needs_its_number(app: Application) {
    let t = Tracked::on(&app).await;
    let sale = t.sale(2, &[t.cleaning()], None);
    assert_eq!(outcomes(&app, &[sale]).await, ["cannot_store"]);
    assert_eq!(Order::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn f021_as4_1_a_tracked_item_in_a_package_makes_the_order(app: Application) {
    let t = Tracked::sold(&app, |t| {
        let parts = [
            asking(holds(&t.f.sells.shoes, 1), "no", "no", true),
            holds(&t.f.kit.pos.detergent, 1),
        ];
        vec![line(&t.f.sells.package, 1, 30_000, &parts)]
    })
    .await;
    assert_eq!(stages(&order(1).await), (None, Some(Stage::ToDo)));
    let items = row(&app, &t, 0).await["items"].clone();
    let shoes = items
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["tracked"] == true);
    assert_eq!(shoes.unwrap()["package"]["name"], "Fresh pair");
}

#[laravel::test]
async fn f021_as4_2_each_step_is_kept_with_who_and_when(app: Application) {
    let t = Tracked::sold(&app, |t| vec![t.cleaning()]).await;
    let ways = [
        ("started", Stage::InProgress, QueueStep::Started),
        ("finished", Stage::Ready, QueueStep::Finished),
        ("released", Stage::Released, QueueStep::Released),
    ];
    for (seq, (name, stage, kept)) in (3..).zip(ways) {
        t.sent(&app, &[t.marks(seq, &[step(name)])]).await;
        let state = order(1).await;
        let last = state.entries.last().unwrap();
        assert_eq!(state.now.stage, stage);
        assert_eq!((last.step, last.ts_ms), (kept, t.at(seq)));
        assert_eq!(last.user_id, t.f.kit.pos.ana.id);
    }
    assert_history_agrees().await;
}

#[laravel::test]
async fn f021_as4_2_each_step_can_be_undone_the_last_one_first(app: Application) {
    let t = Tracked::sold(&app, |t| vec![t.cleaning()]).await;
    let done = ["started", "finished", "released"].map(step);
    let marked: Vec<_> = (3..)
        .zip(&done)
        .map(|(n, s)| t.marks(n, std::slice::from_ref(s)))
        .collect();
    t.sent(&app, &marked).await;
    let back = [Stage::Ready, Stage::InProgress, Stage::ToDo];
    for (seq, stage) in (6..).zip(back) {
        // Record 5 is undone by 6, 4 by 7 and 3 by 8.
        t.sent(&app, &[t.marks(seq, &[undo(11 - seq)])]).await;
        assert_eq!(order(1).await.now.stage, stage);
    }
    assert_history_agrees().await;
}

#[laravel::test]
async fn f021_as4_2_the_owner_marks_and_takes_back_on_the_page(app: Application) {
    let t = Tracked::sold(&app, |t| vec![t.cleaning()]).await;
    let id = order(1).await.order.id;
    let post = async |step: Value| {
        let after = order(1).await.entries.last().map(|e| e.id);
        let body = json!({
            "submit_key": laravel::str::random(32), "after": after, "steps": [step],
        });
        app.post(format!("/orders/{id}/steps"))
            .acting_as(&t.f.kit.pos.owner)
            .from(&t.f.kit.pos.path("/queue"))
            .json(&body)
            .follow_redirects()
            .await
            .assert_inertia()
    };
    post(step("started"))
        .await
        .equals("orders.0.queues.0.step", json!(t.f.kit.pos.shop.id))
        .flash("step.text", "Order 1: Shoe cleaning is in In progress");
    post(step("finished"))
        .await
        .equals("orders.0.queues.0.step", "ready")
        .flash("step.text", "Order 1: Shoe cleaning is ready");
    let undoes = order(1).await.now.queues[0].things[0].undoes_next;
    post(json!({ "step": "undo", "undoes": undoes }))
        .await
        .equals("orders.0.queues.0.step", json!(t.f.kit.pos.shop.id));
}

#[laravel::test]
async fn f021_as4_2_a_step_that_does_not_fit_is_refused(app: Application) {
    let t = Tracked::sold(&app, |t| vec![t.cleaning()]).await;
    let token = t.f.ana.token.clone();
    let mark = async |name: &str| {
        let data = marks_now(&order(1).await, &[step(name)]);
        stored(&app, &token, "queue", data).await;
        app.travel(1.minutes());
    };
    t.refused(&app, &[step("packed")], "step_not_possible")
        .await;
    t.refused(&app, &[step("finished")], "order_changed").await;
    mark("started").await;
    t.refused(&app, &[step("started")], "order_changed").await;
    mark("finished").await;
    t.refused(&app, &[step("finished")], "order_changed").await;
}

#[laravel::test]
async fn f021_as4_2_an_order_of_laundry_alone_is_never_started(app: Application) {
    let t = Tracked::sold(&app, |t| vec![t.wash()]).await;
    for name in ["started", "finished"] {
        t.refused(&app, &[step(name)], "step_not_possible").await;
    }
    let waited = [t.marks(3, &[step("started")])];
    assert_eq!(outcomes(&app, &waited).await, ["cannot_store"]);
}

#[laravel::test]
async fn f021_as4_3_a_wash_and_shoes_are_one_order_in_both_parts(app: Application) {
    let t = Tracked::sold(&app, |t| vec![t.wash(), t.cleaning()]).await;
    assert_eq!(Order::query().count().await.unwrap(), 1);
    assert_eq!(
        stages(&order(1).await),
        (Some(Stage::ToWash), Some(Stage::ToDo))
    );
    let washer = t.f.kit.pos.washer.id;
    let steps = [put_in("washer", 1, washer), step("started")];
    let marked: Vec<_> = (3..).zip(steps).map(|(n, s)| t.marks(n, &[s])).collect();
    t.sent(&app, &marked).await;
    let row = row(&app, &t, 0).await;
    assert_eq!(row["laundry"]["stage"], "washing");
    assert_eq!(row["laundry"]["since_ms"], t.at(3));
    assert_eq!(row["queues"][0]["step"], json!(t.f.kit.pos.shop.id));
    assert_eq!(row["queues"][0]["since_ms"], t.at(4));

    // Each part takes back its own last step.
    t.sent(&app, &[t.marks(5, &[undo(3)])]).await;
    assert_eq!(
        stages(&order(1).await),
        (Some(Stage::ToWash), Some(Stage::InProgress))
    );
    assert_history_agrees().await;
}

#[laravel::test]
async fn f021_as4_4_a_release_needs_a_reason_while_a_part_is_not_ready(app: Application) {
    let t = Tracked::sold(&app, |t| vec![t.wash(), t.cleaning()]).await;
    let done = ["started", "finished"].map(step);
    t.sent(&app, &[t.marks(3, &done)]).await;
    t.refused(&app, &[step("released")], "reason_needed").await;

    let washer = t.f.kit.pos.washer.id;
    let washed = [put_in("washer", 1, washer), step("packed")];
    t.sent(&app, &[t.marks(4, &washed)]).await;
    assert_eq!(order(1).await.now.stage, Stage::Ready);
    t.sent(&app, &[t.marks(5, &[undo(3)])]).await;
    t.refused(&app, &[step("released")], "reason_needed").await;

    let early = because("released", "She is in a hurry");
    t.sent(&app, &[t.marks(6, &[early])]).await;
    let state = order(1).await;
    assert_eq!(state.now.stage, Stage::Released);
    let release = state.release().unwrap();
    assert_eq!(release.reason.as_deref(), Some("She is in a hurry"));
}

#[laravel::test]
async fn f021_as4_6_services_that_are_not_tracked_make_no_order(app: Application) {
    let t = Tracked::on(&app).await;
    let mut sale = t.sale(2, &[t.f.shoes("optional", "required")], None);
    sale["name"] = json!("Mrs. Reyes");
    t.sent(&app, &[sale]).await;
    assert_eq!(Sale::query().count().await.unwrap(), 1);
    assert_eq!(Order::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn f021_as4_7_an_order_of_services_can_be_paid_later(app: Application) {
    let t = Tracked::on(&app).await;
    let mut sale = t.sale(2, &[t.cleaning()], Some(1));
    sale["data"]["payment"] = json!("later");
    t.sent(&app, &[sale]).await;
    assert_eq!(order(1).await.owed_minor, Some(25_000));
    let done = ["started", "finished"].map(step);
    t.sent(&app, &[t.marks(3, &done)]).await;
    t.refused(&app, &[step("released")], "not_paid").await;

    let mut money = paid(2, 1);
    money["amount_minor"] = json!(25_000);
    let money = t.f.ana.record(4, "payment", t.at(4), money);
    t.sent(&app, &[money, t.marks(5, &[step("released")])])
        .await;
    let state = order(1).await;
    assert_eq!((state.owed_minor, state.now.stage), (None, Stage::Released));
}

#[laravel::test]
async fn f021_as4_7_what_is_not_tracked_is_never_paid_later(app: Application) {
    let t = Tracked::on(&app).await;
    let mut sale = t.sale(2, &[t.f.shoes("no", "no")], None);
    sale["data"]["payment"] = json!("later");
    assert_eq!(outcomes(&app, &[sale]).await, ["cannot_store"]);
}

#[laravel::test]
async fn f021_as4_12_not_released_puts_it_back_in_both_parts(app: Application) {
    let t = Tracked::sold(&app, |t| vec![t.wash(), t.cleaning()]).await;
    let early = because("released", "She is in a hurry");
    t.sent(
        &app,
        &[t.marks(3, &[step("started")]), t.marks(4, &[early])],
    )
    .await;
    assert_eq!(order(1).await.now.stage, Stage::Released);
    let mut back = undo(4);
    back["reason"] = json!("The wrong bag");
    t.sent(&app, &[t.marks(5, &[back])]).await;
    assert_eq!(
        stages(&order(1).await),
        (Some(Stage::ToWash), Some(Stage::InProgress))
    );
    assert_eq!(row(&app, &t, 0).await["number"], 1);
}

#[laravel::test]
async fn f021_as1_8_orders_stay_when_the_service_is_no_longer_tracked(app: Application) {
    let t = Tracked::sold(&app, |t| vec![t.cleaning()]).await;
    let mut off = ItemChanges::default();
    off.asked.tracked = Some(false);
    change(&t.f.kit, &t.f.sells.shoes, off).await;
    assert_eq!(order(1).await.now.stage, Stage::ToDo);
    t.sent(&app, &[t.marks(3, &[step("started")])]).await;
    assert_eq!(order(1).await.now.stage, Stage::InProgress);
    t.sent(&app, &[t.sale(4, &[t.f.shoes("no", "no")], None)])
        .await;
    assert_eq!(Order::query().count().await.unwrap(), 1);
}

#[laravel::test]
async fn f021_as4_1_a_voided_order_stays_only_when_it_was_worked_on(app: Application) {
    let t = Tracked::on(&app).await;
    let sales = [
        t.sale(2, &[t.cleaning()], Some(1)),
        t.sale(3, &[t.cleaning()], Some(2)),
    ];
    t.sent(&app, &sales).await;
    t.sent(&app, &[t.marks(4, &[step("started")])]).await;
    for number in [1, 2] {
        let sale = order(number).await.sale;
        app.post(format!("/sales/{}/voids", sale.id))
            .acting_as(&t.f.kit.pos.owner)
            .form([("reason", "Wrong order")])
            .await;
        assert_eq!(order(number).await.void, app::models::SaleState::Voided);
    }
    let numbers = async || {
        let page = owner_page(&app, &t.f.kit, "queue").await.assert_inertia();
        let rows = page.prop("orders").unwrap().as_array().unwrap().clone();
        let numbers = rows.iter().map(|o| o["number"].as_i64().unwrap());
        numbers.collect::<Vec<_>>()
    };
    assert_eq!(numbers().await, [1], "2 was never touched");
}

#[laravel::test]
async fn f021_as4_1_services_are_never_in_sold_against_counted(app: Application) {
    let t = Tracked::sold(&app, |t| vec![t.cleaning()]).await;
    t.sent(&app, &[t.marks(3, &[because("released", "In a hurry")])])
        .await;
    let sale = order(1).await.sale;
    let shift = format!("/shifts/{}/reconciliation", sale.shift_id.unwrap());
    let page = app
        .get(shift)
        .acting_as(&t.f.kit.pos.owner)
        .await
        .assert_inertia();
    page.equals("loads.waiting", json!({ "washes": 0, "dries": 0 }))
        .equals("loads.not_done", json!([]));
}

#[test]
fn f021_as4_15_photos_can_change_until_the_work_of_their_part_starts() {
    let text = include_str!("fixtures/queue_orders.json");
    let examples: Examples = serde_json::from_str(text).unwrap();
    assert!(examples.photos.len() > 20);
    for example in &examples.photos {
        let (things, queues) = (&example.things, &example.shop_queues);
        let (washes, dries) = (example.washes, example.dries);
        let sold = of_example(washes, dries, things, queues, example.sold_ms);
        for at in &example.at {
            let mut by_then = steps(&example.entries);
            by_then.retain(|step| step.ts_ms <= at.ms);
            let now = replay(&sold, &[], &by_then);
            let all = sold.things.iter().map(|(piece, _)| *piece);
            let open: Vec<_> = all.filter(|piece| now.photos_open(*piece)).collect();
            assert_eq!(
                (now.laundry_photos_open(), open),
                (at.laundry, pieces(&at.open)),
                "{}, at {}",
                example.what,
                at.ms
            );
        }
    }
}
