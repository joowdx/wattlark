//! 028 US5: the owner changes a queue that has orders, and nothing of them is lost.

use crate::f028_orders;

use app::actions::queues;
use f028_orders::f014::*;
use f028_orders::*;
use laravel::inertia::AssertablePage;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn setup_page(o: &Orders<'_>) -> AssertablePage {
    owner_page(o.app, o.kit(), "queues").await.assert_inertia()
}

/// The queue Shoes on the page Queues.
async fn on_queues(o: &Orders<'_>) -> Value {
    let page = setup_page(o).await;
    let queues = page.prop("queues").unwrap().as_array().unwrap();
    let shoes = queues.iter().find(|q| q["id"] == json!(o.shoes.queue.id));
    shoes.unwrap().clone()
}

/// The page Queues after the owner saved Shoes without Drying, which was said to have `orders`.
async fn without_drying(o: &Orders<'_>, orders: i64) -> AssertablePage {
    let page = setup_page(o).await;
    let step = |name: &str| json!({ "id": at(&o.shoes, name), "name": name });
    let body = json!({
        "name": "Shoes",
        "steps": [step("To do"), step("Cleaning")],
        "removed": [{ "id": at(&o.shoes, "Drying"), "orders": orders }],
        "revision": page.prop("revision").unwrap(),
    });
    let request = o.app.patch(format!("/queues/{}", o.shoes.queue.id));
    let request = request
        .acting_as(&o.kit().pos.owner)
        .from(&o.kit().pos.path("/queues"))
        .json(&body);
    request.follow_redirects().await.assert_inertia()
}

fn steps_now(o: &Orders<'_>) -> Vec<(Option<Uuid>, &'static str)> {
    let step = |name: &'static str| (Some(at(&o.shoes, name)), name);
    vec![step("To do"), step("Cleaning"), step("Drying")]
}

/// Order 1 with two pairs in Drying and one in To do, order 2 with one in Drying.
async fn drying(o: &Orders<'_>) {
    o.sold(1, &[o.pairs(3)]).await;
    o.sold(2, &[o.pairs(1)]).await;
    let two = [item(1, 1), item(1, 2)];
    let one = [item(1, 1)];
    o.marked(1, &[goes(&o.shoes, "To do", "Drying", &two)])
        .await;
    o.marked(2, &[goes(&o.shoes, "To do", "Drying", &one)])
        .await;
}

async fn order_page(o: &Orders<'_>, number: i64) -> AssertablePage {
    let url = format!("/orders/{}", order(number).await.order.id);
    let page = o.app.get(url).acting_as(&o.kit().pos.owner).await;
    page.assert_inertia()
}

fn assert_saved(page: &AssertablePage) {
    let errors = page.prop("errors").cloned().unwrap_or(json!({}));
    assert_eq!(errors, json!({}));
}

#[laravel::test]
async fn f028_as5_1_what_was_in_a_removed_step_is_in_the_one_before(app: Application) {
    let o = Orders::on(&app).await;
    drying(&o).await;
    let shown = on_queues(&o).await;
    let count = |name: &str| shown["step_orders"][at(&o.shoes, name).to_string()].clone();
    assert_eq!(count("Drying"), 2, "orders, not pairs");
    assert_eq!(count("Cleaning"), 0);
    assert_eq!(count("To do"), 1);
    assert_eq!(shown["orders"], 2);

    let marks = order(1).await.entries.len();
    assert_saved(&without_drying(&o, 2).await);
    let steps = o.steps_in(&o.shoes, 1).await;
    assert_eq!(steps, ["Cleaning", "Cleaning", "To do"]);
    assert_eq!(o.steps_in(&o.shoes, 2).await, ["Cleaning"]);
    assert_eq!(order(1).await.entries.len(), marks);
    o.page().await.has_count("orders", 2);
    let page = order_page(&o, 1).await;
    let steps = page.prop("steps").unwrap().as_array().unwrap();
    let last = steps.last().unwrap();
    assert_eq!(last["step_name"], "Drying", "as it was called then");
    assert_history_agrees().await;
}

#[laravel::test]
async fn f028_as5_1_the_owner_hears_when_the_number_is_another_by_then(app: Application) {
    let o = Orders::on(&app).await;
    drying(&o).await;
    let done = goes(&o.shoes, "Drying", "Ready", &[item(1, 1)]);
    o.marked(2, &[done]).await;
    let page = without_drying(&o, 2).await;
    page.equals("errors._code", "orders_moved");
    let errors = page.prop("errors").unwrap();
    assert_eq!(errors["removed.0.orders"], "1 order is in Drying now.");
    assert_eq!(on_queues(&o).await["steps"].as_array().unwrap().len(), 3);
    assert_saved(&without_drying(&o, 1).await);
    let steps = o.steps_in(&o.shoes, 1).await;
    assert_eq!(steps, ["Cleaning", "Cleaning", "To do"]);
}

#[laravel::test]
async fn f028_as5_2_each_item_stays_where_it_is(app: Application) {
    let o = Orders::on(&app).await;
    drying(&o).await;
    let mut steps = steps_now(&o);
    steps[1].1 = "Washing";
    steps.swap(1, 2);
    steps.push((None, "Polishing"));
    let shoes = change(o.kit(), &o.shoes, steps, &[]).await.unwrap();
    let there = o.steps_in(&shoes, 1).await;
    assert_eq!(there, ["Drying", "Drying", "To do"]);
    let on = goes(&shoes, "Drying", "Polishing", &[item(1, 1)]);
    o.asked(1, &[on]).await;
    let there = o.steps_in(&shoes, 1).await;
    assert_eq!(there, ["Polishing", "Drying", "To do"]);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f028_as5_2_what_is_ready_stays_ready(app: Application) {
    let o = Orders::on(&app).await;
    o.sold(1, &[o.pairs(1)]).await;
    let done = goes(&o.shoes, "To do", "Ready", &[item(1, 1)]);
    o.marked(1, &[done]).await;
    let mut steps = steps_now(&o);
    steps.push((None, "Polishing"));
    let shoes = change(o.kit(), &o.shoes, steps, &[]).await.unwrap();
    assert_eq!(o.steps_in(&shoes, 1).await, ["Ready"]);
}

#[laravel::test]
async fn f028_as5_3_a_queue_with_an_order_stays(app: Application) {
    let o = Orders::on(&app).await;
    o.sold(1, &[o.pairs(2)]).await;
    let out = async |piece: i64| {
        let step = release_because(&[item(1, piece)], "In a hurry");
        o.asked(1, &[step]).await;
    };
    out(1).await;
    let sent = async || {
        let request = app.delete(format!("/queues/{}", o.shoes.queue.id));
        let request = request
            .acting_as(&o.kit().pos.owner)
            .from(&o.kit().pos.path("/queues"));
        request.follow_redirects().await.assert_inertia()
    };
    sent()
        .await
        .equals("errors._code", "queue_needed")
        .equals("errors.queue", "1 order is in it.");
    out(2).await;
    assert_saved(&sent().await);
    let shoes = now(&o.shoes.queue).await;
    assert!(shoes.queue.removed_ms.is_some());
}

#[laravel::test]
async fn f028_as5_4_an_old_order_still_says_its_queue_and_steps(app: Application) {
    let o = Orders::on(&app).await;
    drying(&o).await;
    for number in 1..=2 {
        let all = json!({ "step": "released", "reason": "In a hurry" });
        o.asked(number, &[all]).await;
    }
    let actor = o.kit().pos.owner.id;
    queues::remove(actor, &o.shoes.queue).await.unwrap();
    let page = o.page().await.reload_only(&["released", "queues"]).await;
    let queues = page.prop("queues").unwrap().as_array().unwrap();
    let id = json!(o.shoes.queue.id);
    let shoes = queues.iter().find(|q| q["id"] == id).unwrap();
    assert_eq!(shoes["name"], "Shoes");
    assert!(shoes["removed_ms"].is_i64());
    let rows = page.prop("released").unwrap().as_array().unwrap();
    let row = rows.iter().find(|row| row["number"] == 1).unwrap();
    assert_eq!(row["queues"][0]["queue_id"], id);

    let page = order_page(&o, 1).await;
    let steps = page.prop("steps").unwrap().as_array().unwrap();
    assert!(steps.iter().any(|s| s["step_name"] == "Drying"));
    page.has_count("queues", 3);
    assert_history_agrees().await;
}

/// A tablet without a connection marked a step that the owner removed meanwhile.
#[laravel::test]
async fn f028_as5_1_a_late_mark_on_a_removed_step_is_kept(app: Application) {
    let o = Orders::on(&app).await;
    o.sold(1, &[o.pairs(2)]).await;
    let gone = [(at(&o.shoes, "Drying"), 0)];
    let steps = steps_now(&o)[..2].to_vec();
    change(o.kit(), &o.shoes, steps, &gone).await.unwrap();
    let late = goes(&o.shoes, "To do", "Drying", &[item(1, 1)]);
    let mark = o.marked(1, &[late]).await;
    let steps = o.steps_in(&o.shoes, 1).await;
    assert_eq!(steps, ["Cleaning", "To do"]);
    let state = order(1).await;
    let entry = state.entries.iter().find(|e| e.id == mark).unwrap();
    assert_eq!(entry.to_step_id, Some(at(&o.shoes, "Drying")));
    let done = goes(&o.shoes, "Cleaning", "Ready", &[item(1, 1)]);
    o.asked(1, &[done]).await;
    assert_eq!(o.steps_in(&o.shoes, 1).await, ["Ready", "To do"]);
}
