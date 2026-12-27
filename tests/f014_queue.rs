//! 014 US2: the queue beside the machines: groups, what a machine holds, and what a void leaves.

use crate::f014_common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::actions::{Made, void_decisions, void_requests};
use app::models::{Machine, MachineKind, Order, Outcome, QueueEntry, QueueStep};
use app::services::order_replay::Stage;
use app::services::order_states;
use app::services::queue_view::QueueView;
use f014_common::*;
use laravel::db;
use laravel::inertia::AssertablePage;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn numbers(page: &AssertablePage) -> Vec<(i64, String)> {
    let orders = page.prop("orders").unwrap().as_array().unwrap().clone();
    let of = |o: &Value| (o["number"].as_i64().unwrap(), text(&o["stage"]));
    orders.iter().map(of).collect()
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_owned()
}

fn machine_named(page: &AssertablePage, name: &str) -> Value {
    let machines = page.prop("machines").unwrap().as_array().unwrap().clone();
    machines.into_iter().find(|m| m["name"] == name).unwrap()
}

#[laravel::test]
async fn f014_as2_1_the_queue_lists_every_order_with_its_stage_sold_first_first(app: Application) {
    let f = floor(&app).await;
    let one = f.sell(1, 1, Some("Ana")).await;
    let two = f.sell(1, 1, None).await;
    let three = f.sell(0, 1, None).await;
    f.marked(&two, &[put_in(wash(1), &f.washer2)]).await;
    let page = f.page().await;
    let want = [
        (one.number, "to_wash".to_owned()),
        (two.number, "washing".to_owned()),
        (three.number, "to_dry".to_owned()),
    ];
    assert_eq!(numbers(&page), want);
    page.equals("orders.0.name", "Ana")
        .equals("orders.0.since_ms", f.sale(&one).await.ts_ms)
        .equals("orders.0.runs.0.item", "Wash")
        .equals("orders.1.name", json!(null));
}

#[laravel::test]
async fn f014_as2_2_every_machine_in_use_has_its_state_and_its_order(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 0, None).await;
    f.marked(&order, &[put_in(wash(1), &f.washer2)]).await;
    update!(Machine::query().filter(Machine::id.eq(f.p.washer.id)) { active: false })
        .await
        .unwrap();
    let page = f.page().await;
    let washer = machine_named(&page, "Washer 2");
    assert_eq!(washer["status"]["code"], "no_meter");
    assert_eq!(washer["orders"], json!([order.id]));
    assert_eq!(page.prop("machines").unwrap().as_array().unwrap().len(), 3);
}

#[laravel::test]
async fn f014_as2_2_a_retired_machine_is_still_named_on_the_order_in_it(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 0, None).await;
    f.marked(&order, &[put_in(wash(1), &f.washer2)]).await;
    update!(Machine::query().filter(Machine::id.eq(f.washer2.id)) { active: false })
        .await
        .unwrap();
    f.page()
        .await
        .equals("orders.0.stage", "washing")
        .equals("orders.0.runs.0.machine.name", "Washer 2");
}

#[laravel::test]
async fn f014_as2_8_a_finished_machine_keeps_its_order(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 1, None).await;
    f.marked(&order, &[put_in(wash(1), &f.washer2)]).await;
    let cycle = f.starts(&f.washer2).await;
    f.wait(30 * MIN);
    let page = f.page().await;
    page.equals("orders.0.runs.0.finished_ms", Value::Null);
    f.ends(&f.washer2, cycle).await;
    let ended = f.now();
    f.wait(120 * MIN);
    let page = f.page().await;
    page.equals("orders.0.stage", "washing")
        .equals("orders.0.runs.0.finished_ms", ended)
        .equals("orders.0.runs.0.again", false);
    assert_eq!(
        machine_named(&page, "Washer 2")["orders"],
        json!([order.id])
    );
}

#[laravel::test]
async fn f014_as2_12_a_machine_that_started_again_no_longer_holds_the_order(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 1, None).await;
    f.marked(&order, &[put_in(wash(1), &f.washer2)]).await;
    let first = f.starts(&f.washer2).await;
    f.wait(30 * MIN);
    f.ends(&f.washer2, first).await;
    f.wait(MIN);
    let second = f.starts(&f.washer2).await;
    f.wait(MIN);

    let page = f.page().await;
    page.equals("orders.0.stage", "washing")
        .equals("orders.0.runs.0.again", true);
    assert_eq!(machine_named(&page, "Washer 2")["orders"], json!([]));

    // Another order goes in it without a question.
    let next = f.sell(1, 0, None).await;
    f.marked(&next, &[put_in(wash(1), &f.washer2)]).await;
    f.undone(&next, None).await.equals("errors", json!({}));

    // Still in it: the cycle that runs now is its own, and the one after it is not.
    let page = f.marked(&order, &[on("still_in", wash(1))]).await;
    page.equals("orders.0.runs.0.again", false);
    f.wait(30 * MIN);
    f.ends(&f.washer2, second).await;
    f.wait(MIN);
    f.starts(&f.washer2).await;
    f.page().await.equals("orders.0.runs.0.again", true);
}

#[laravel::test]
async fn f014_as2_12_a_wash_marked_after_its_cycle_ended_stays_through_the_next(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 0, None).await;
    let first = f.starts(&f.washer2).await;
    f.wait(30 * MIN);
    f.ends(&f.washer2, first).await;
    f.wait(MIN);
    f.marked(&order, &[put_in(wash(1), &f.washer2)]).await;
    f.starts(&f.washer2).await;
    f.wait(MIN);
    f.page().await.equals("orders.0.runs.0.again", false);
}

async fn void(f: &Floor<'_>, order: &Order) {
    let sale = f.sale(order).await;
    let made = Made::at(f.now());
    void_requests::request(&f.p.owner, &sale, "Wrong order", None, &made)
        .await
        .unwrap();
    f.wait(SEC);
}

#[laravel::test]
async fn f014_fr012_a_void_waiting_for_the_owner_shows_on_the_order(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 0, None).await;
    let sale = f.sale(&order).await;
    let request = create!(app::models::VoidRequest {
        shop_id: sale.shop_id,
        sale_id: sale.id,
        reason: "Wrong order".to_owned(),
        requested_by: f.p.ana.id,
        ts_ms: f.now(),
        arrived_ms: f.now(),
        time_certain: true,
    })
    .await
    .unwrap();
    f.page().await.equals("orders.0.void", "requested");
    void_decisions::decide(&f.p.owner, &request, Outcome::Reject, None, f.now())
        .await
        .unwrap();
    f.page().await.equals("orders.0.void", json!(null));
}

#[laravel::test]
async fn f014_fr012_a_voided_order_never_put_in_leaves_the_queue(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 0, None).await;
    void(&f, &order).await;
    f.page().await.equals("orders", json!([]));
    let page = f.mark(&order, &[put_in(wash(1), &f.washer2)]).await;
    page.equals("errors._code", "step_not_possible");
}

#[laravel::test]
async fn f014_fr012_a_voided_order_stays_in_each_stage_until_released(app: Application) {
    let f = floor(&app).await;
    let steps = [
        put_in(wash(1), &f.p.washer),
        on("take_out", wash(1)),
        put_in(dry(1), &f.p.dryer),
        on("take_out", dry(1)),
        step("packed"),
    ];
    let stages = ["washing", "to_dry", "drying", "to_fold", "ready"];
    for (done, stage) in stages.into_iter().enumerate() {
        let order = f.sell(1, 1, None).await;
        for step in &steps[..=done] {
            f.marked(&order, std::slice::from_ref(step)).await;
        }
        void(&f, &order).await;
        f.page()
            .await
            .equals("orders.0.stage", stage)
            .equals("orders.0.void", "voided");
        let reason = because(step("released"), "Voided");
        f.marked(&order, &[reason])
            .await
            .equals("orders", json!([]));
    }
}

#[laravel::test]
async fn f014_fr012_a_voided_order_whose_only_put_in_is_taken_back_leaves(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 0, None).await;
    f.marked(&order, &[put_in(wash(1), &f.washer2)]).await;
    void(&f, &order).await;
    f.undone(&order, None).await.equals("orders", json!([]));
}

#[laravel::test]
async fn f014_fr012_a_put_in_that_arrives_late_brings_a_voided_order_back(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 0, None).await;
    let put_in_ms = f.now();
    f.wait(MIN);
    void(&f, &order).await;
    assert!(
        order_states::in_queue(f.p.shop.id)
            .await
            .unwrap()
            .is_empty()
    );
    create!(QueueEntry {
        shop_id: order.shop_id,
        order_id: order.id,
        step: QueueStep::PutIn,
        run_kind: Some(MachineKind::Washer),
        run_no: Some(1),
        machine_id: Some(f.washer2.id),
        user_id: f.p.ana.id,
        ts_ms: put_in_ms,
        arrived_ms: f.now(),
        time_certain: true,
        submit_key: laravel::str::random(32),
        position: 1,
    })
    .await
    .unwrap();
    f.page()
        .await
        .equals("orders.0.stage", "washing")
        .equals("orders.0.void", "voided");
}

#[laravel::test]
async fn f014_sc009_a_hundred_orders_take_as_many_queries_as_one(app: Application) {
    let f = floor(&app).await;
    let count = Arc::new(AtomicUsize::new(0));
    let seen = count.clone();
    db::listen(move |_| {
        seen.fetch_add(1, Ordering::SeqCst);
    });
    let queries = async || {
        let before = count.load(Ordering::SeqCst);
        let shown = QueueView::of(f.p.shop.id).await.unwrap().orders.len();
        f.page().await;
        (shown, count.load(Ordering::SeqCst) - before)
    };
    let first = f.sell(1, 1, Some("Ana")).await;
    f.marked(&first, &[put_in(wash(1), &f.p.washer)]).await;
    let (_, for_one) = queries().await;
    for _ in 1..100 {
        let order = f.sell(1, 1, Some("Ben")).await;
        let step = answered(put_in(wash(1), &f.p.washer), "together");
        f.marked(&order, &[step]).await;
    }
    assert_eq!(queries().await, (100, for_one));
    assert_eq!(f.stage(&first).await, Stage::Washing);
}
