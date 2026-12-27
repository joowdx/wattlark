//! 014 US3: an order is released once, by a known person, and what was not done is kept.

use crate::f014_common;

use app::actions::{Made, void_requests};
use app::models::{MachineKind, Order, QueueStep};
use app::services::order_replay::{RunState, Stage};
use f014_common::f003::count;
use f014_common::*;
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const DAY: i64 = 24 * 60 * MIN;

/// An order washed, dried and packed.
async fn ready(f: &Floor<'_>, name: Option<&str>) -> Order {
    let order = f.sell(1, 1, name).await;
    for step in [
        put_in(wash(1), &f.p.washer),
        put_in(dry(1), &f.p.dryer),
        step("packed"),
    ] {
        f.marked(&order, &[step]).await;
    }
    order
}

/// The queue page after a search asked it for the released orders.
async fn searched(f: &Floor<'_>) -> AssertablePage {
    f.page().await.reload_only(&["released"]).await
}

fn released_numbers(page: &AssertablePage) -> Vec<i64> {
    let orders = page.prop("released").unwrap().as_array().unwrap();
    let numbers = orders.iter().map(|o| o["number"].as_i64().unwrap());
    numbers.collect()
}

#[laravel::test]
async fn f014_as3_1_a_ready_order_leaves_the_queue_with_who_and_when(app: Application) {
    let f = floor(&app).await;
    let order = ready(&f, Some("Ana")).await;
    let at = f.now();
    let page = f.marked(&order, &[step("released")]).await;

    page.equals("orders", json!([]))
        .missing("released")
        .flash("step.text", format!("{} was released", order.number))
        .flash("step.released", true);
    searched(&f)
        .await
        .equals("released.0.name", "Ana")
        .equals("released.0.stage", "released")
        .equals(
            "released.0.released",
            json!({
                "ms": at,
                "by": f.p.owner.username,
                "device": null,
                "early": false,
                "reason": null,
            }),
        );
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_as3_2_released_orders_are_found_for_30_days(app: Application) {
    let f = floor(&app).await;
    let first = ready(&f, Some("Ana")).await;
    f.marked(&first, &[step("released")]).await;
    f.wait(2 * DAY);
    let second = ready(&f, Some("Ben")).await;
    f.marked(&second, &[step("released")]).await;

    f.wait(27 * DAY);
    let page = searched(&f).await;
    assert_eq!(released_numbers(&page), [second.number, first.number]);
    page.equals("released.0.name", "Ben")
        .equals("released.1.name", "Ana");

    f.wait(2 * DAY);
    assert_eq!(released_numbers(&searched(&f).await), [second.number]);
}

#[laravel::test]
async fn f014_as3_3_an_order_not_ready_is_released_only_with_a_reason(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 1, None).await;
    f.marked(&order, &[put_in(wash(1), &f.p.washer)]).await;
    let page = f.mark(&order, &[step("released")]).await;
    page.equals("errors._code", "reason_needed")
        .equals("orders.0.stage", "washing");

    f.marked(&order, &[because(step("released"), "In a hurry")])
        .await
        .equals("orders", json!([]));
    let page = searched(&f).await;
    page.equals("released.0.released.reason", "In a hurry");
}

#[laravel::test]
async fn f014_as3_4_a_dry_that_was_not_done_is_kept_and_the_sale_stays(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 1, None).await;
    f.marked(&order, &[put_in(wash(1), &f.p.washer)]).await;
    let before = f.sale(&order).await;
    f.marked(&order, &[because(step("released"), "Taken home wet")])
        .await;

    let state = f.state(&order).await;
    let washed = state.now.run(run(MachineKind::Washer, 1)).unwrap();
    let dry = state.now.run(run(MachineKind::Dryer, 1)).unwrap();
    assert_eq!(washed.state, RunState::Out);
    assert_eq!(dry.state, RunState::NotDone);
    assert_eq!(dry.reason.as_deref(), Some("Taken home wet"));
    let after = f.sale(&order).await;
    assert_eq!(after.total_minor, before.total_minor);
    assert_eq!(after.lines().await.unwrap().len(), 2);
    assert_eq!(count("void_requests").await, 0);
}

#[laravel::test]
async fn f014_as3_5_not_released_puts_the_order_back_where_it_was(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 1, None).await;
    f.marked(&order, &[put_in(wash(1), &f.p.washer)]).await;
    let since = f.state(&order).await.now.since_ms;
    f.marked(&order, &[because(step("released"), "In a hurry")])
        .await;

    let page = f.undone(&order, None).await;
    page.equals("errors.reason", "Say why it is not released.");
    assert_eq!(f.stage(&order).await, Stage::Released);

    let page = f.undone(&order, Some("Wrong bag")).await;
    page.equals("errors", json!({}))
        .equals("orders.0.stage", "washing")
        .equals("orders.0.since_ms", since)
        .equals("orders.0.runs.1.state", "waiting")
        .equals("orders.0.runs.1.reason", Value::Null);
    assert_eq!(released_numbers(&searched(&f).await), [0; 0]);
    let undo = f.state(&order).await.entries.pop().unwrap();
    assert_eq!(undo.step, QueueStep::Undo);
    assert_eq!(undo.reason.as_deref(), Some("Wrong bag"));
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_as3_6_the_second_release_changes_nothing_and_says_when(app: Application) {
    let f = floor(&app).await;
    let order = ready(&f, None).await;
    let shown = f.last_entry(&order).await;
    let at = f.now();
    f.marked(&order, &[step("released")]).await;
    let steps = count("queue_entries").await;

    let again = json!({
        "submit_key": laravel::str::random(32),
        "after": shown,
        "steps": [step("released")],
    });
    let page = f.post(&order, again).await;
    page.equals("errors._code", "already_released");
    let page = f.mark(&order, &[step("released")]).await;
    page.equals("errors._code", "already_released");
    assert_eq!(count("queue_entries").await, steps);
    let page = searched(&f).await;
    page.equals("released.0.released.ms", at);
}

#[laravel::test]
async fn f014_fr016_a_voided_order_that_stayed_is_released_without_payment(app: Application) {
    let f = floor(&app).await;
    let order = ready(&f, None).await;
    let sale = f.sale(&order).await;
    void_requests::request(&f.p.owner, &sale, "Wrong order", None, &Made::at(f.now()))
        .await
        .unwrap();
    f.wait(SEC);
    f.page().await.equals("orders.0.void", "voided");
    f.marked(&order, &[step("released")]).await;
    f.page().await.equals("orders", json!([]));
    searched(&f).await.equals("released.0.void", "voided");
}
