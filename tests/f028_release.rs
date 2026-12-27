//! 028 US4: an order is given back in parts, by single item and by load.

use crate::f028_orders;

use app::actions::{Made, void_requests};
use app::models::SaleState;
use app::services::order_replay::Stage;
use app::support::now_ms;
use f028_orders::f014::*;
use f028_orders::*;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn pairs(pieces: &[i64]) -> Vec<Value> {
    pieces.iter().map(|piece| item(1, *piece)).collect()
}

/// Order `number` of three pairs, of which `ready` are ready.
async fn three(o: &Orders<'_>, number: i64, ready: &[i64]) {
    o.sold(number, &[o.pairs(3)]).await;
    if !ready.is_empty() {
        let step = goes(&o.shoes, "To do", "Ready", &pairs(ready));
        o.marked(number, &[step]).await;
    }
}

#[laravel::test]
async fn f028_as4_1_all_that_is_left_goes_with_one_tap(app: Application) {
    let o = Orders::on(&app).await;
    three(&o, 1, &[1, 2, 3]).await;
    o.asked(1, &[release(&[item(1, 1)])]).await;
    assert_eq!(o.left(1).await, 2);
    o.asked(1, &[step("released")]).await;
    let state = order(1).await;
    assert_eq!(state.now.stage, Stage::Released);
    assert_eq!(state.now.releases.len(), 2);
    assert_eq!(o.row("orders", 1).await, None);
    assert!(o.row("released_today", 1).await.is_some());
    assert_history_agrees().await;
}

#[laravel::test]
async fn f028_as4_2_each_thing_that_is_left_has_its_step(app: Application) {
    let o = Orders::on(&app).await;
    let lines = [o.pairs(2), o.irons(1), o.washes(2), o.dries(2)];
    o.sold(1, &lines).await;
    let row = o.row("orders", 1).await.unwrap();
    let count = |of: &Value| of.as_array().unwrap().len();
    assert_eq!(count(&row["queues"][0]["things"]), 2);
    assert_eq!(count(&row["queues"][1]["things"]), 1);
    let loads = row["laundry"]["loads"].as_array().unwrap();
    assert_eq!(loads.len(), 2);
    let first = json!([load("washer", 1), load("dryer", 1)]);
    assert_eq!(loads[0]["things"], first, "a dry goes with its wash");
}

#[laravel::test]
async fn f028_as4_4_the_others_stay_in_their_steps(app: Application) {
    let o = Orders::on(&app).await;
    three(&o, 1, &[1]).await;
    let out = o.marked(1, &[release(&pairs(&[1]))]).await;
    assert_eq!(o.steps_in(&o.shoes, 1).await, ["out", "To do", "To do"]);
    let row = o.row("orders", 1).await.unwrap();
    assert_eq!(row["released"], Value::Null, "some of it is left");
    let made = &row["releases"][0];
    assert_eq!(made["id"], json!(out));
    assert_eq!(made["things"], json!([item(1, 1)]));
    assert_eq!(made["by"], o.kit().pos.ana.username.as_str());
    assert_eq!(made["early"], false);
    assert_eq!(row["queues"][0]["things"][0]["released"], json!(out));
    assert_history_agrees().await;
}

#[laravel::test]
async fn f028_as4_5_one_load_leaves_and_its_machine_is_free(app: Application) {
    let o = Orders::on(&app).await;
    o.sold(1, &[o.washes(2)]).await;
    let washer = o.kit().pos.washer.id;
    o.marked(1, &[put_in("washer", 1, washer)]).await;
    let holds = async || {
        let page = o.page().await;
        let machines = page.prop("machines").unwrap().as_array().unwrap().clone();
        let one = machines.into_iter().find(|m| m["id"] == json!(washer));
        one.unwrap()["orders"].as_array().unwrap().len()
    };
    assert_eq!(holds().await, 1);
    let out = [release_because(&[load("washer", 1)], "She waits for it")];
    o.asked(1, &out).await;
    assert_eq!(holds().await, 0);
    assert_eq!(stage(1).await, Stage::ToWash);
    assert_eq!(o.left(1).await, 1);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f028_as4_6_a_queue_can_be_released_while_the_laundry_is_not(app: Application) {
    let o = Orders::on(&app).await;
    o.sold(1, &[o.washes(1), o.pairs(2)]).await;
    let shoes = [item(2, 1), item(2, 2)];
    o.marked(1, &[goes(&o.shoes, "To do", "Ready", &shoes)])
        .await;
    o.asked(1, &[release(&shoes)]).await;
    let row = o.row("orders", 1).await.unwrap();
    assert_eq!(row["queues"][0]["step"], "released");
    assert_eq!(row["laundry"]["stage"], "to_wash");
    assert_eq!(row["stage"], "to_wash");
}

#[laravel::test]
async fn f028_as4_7_only_what_is_ticked_and_not_ready_needs_a_reason(app: Application) {
    let o = Orders::on(&app).await;
    o.sold(1, &[o.washes(2), o.pairs(2)]).await;
    let washer = o.kit().pos.washer.id;
    o.marked(1, &[put_in("washer", 1, washer)]).await;
    let first = [load("washer", 1)];
    let answer = o.refused(1, &[release(&first)], "reason_needed").await;
    let runs = json!([{ "kind": "washer", "no": 1 }]);
    assert_eq!(answer["runs"], runs, "the other wash is not asked about");
    let shoe = [release(&[item(2, 1)])];
    o.refused(1, &shoe, "reason_needed").await;
    o.asked(1, &[release_because(&first, "In a hurry")]).await;
    assert!(order(1).await.now.releases[0].early);
}

#[laravel::test]
async fn f028_as4_8_the_whole_order_is_paid_with_the_first_thing(app: Application) {
    let o = Orders::on(&app).await;
    let sale = o.sold_as(1, &[o.pairs(2)], true).await;
    o.marked(1, &[goes(&o.shoes, "To do", "Ready", &pairs(&[1, 2]))])
        .await;
    let first = pairs(&[1]);
    let answer = o.refused(1, &[release(&first)], "not_paid").await;
    assert_eq!(answer["owed_minor"], 50_000);

    let mut money = paid(sale, 1);
    money["amount_minor"] = json!(50_000);
    money["release"] = json!(true);
    money["things"] = json!(first);
    stored(&app, o.token(), "payment", money).await;
    assert_eq!(order(1).await.owed_minor, None);
    assert_eq!(o.steps_in(&o.shoes, 1).await, ["out", "Ready"]);
    app.travel(1.minutes());
    o.asked(1, &[step("released")]).await;
    assert_eq!(stage(1).await, Stage::Released);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f028_as4_8_the_owner_can_release_some_without_the_money(app: Application) {
    let o = Orders::on(&app).await;
    o.sold_as(1, &[o.pairs(2)], true).await;
    o.marked(1, &[goes(&o.shoes, "To do", "Ready", &pairs(&[1, 2]))])
        .await;
    let page = o.owner(1, &[release(&pairs(&[1]))]).await;
    page.equals("errors._code", "reason_needed");
    let step = release_because(&pairs(&[1]), "She pays on Friday");
    let page = o.owner(1, &[step]).await;
    page.flash("step.text", "Order 1: Shoe cleaning 1 was released");
    assert_eq!(order(1).await.owed_minor, Some(50_000), "it stays owed");
    let unpaid = owner_page(&app, o.kit(), "unpaid").await.assert_inertia();
    unpaid
        .has_count("orders", 1)
        .has_count("orders.0.releases", 1)
        .has_count("queues", 3);
}

#[laravel::test]
async fn f028_as4_9_releases_are_taken_back_in_any_order(app: Application) {
    let o = Orders::on(&app).await;
    let orders = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    for (number, back) in (1..).zip(orders) {
        three(&o, number, &[1, 2, 3]).await;
        let mut made: Vec<Uuid> = Vec::new();
        for piece in 1..=3 {
            made.push(o.marked(number, &[release(&pairs(&[piece]))]).await);
        }
        assert_eq!(stage(number).await, Stage::Released);
        let mut steps = ["out"; 3];
        for which in back {
            o.marked(number, &[undo(made[which], None)]).await;
            steps[which] = "Ready";
            assert_eq!(o.steps_in(&o.shoes, number).await, steps, "{back:?}");
        }
    }
    assert_history_agrees().await;
}

#[laravel::test]
async fn f028_as4_9_what_is_back_is_in_the_step_it_was_in(app: Application) {
    let o = Orders::on(&app).await;
    three(&o, 1, &[]).await;
    o.marked(1, &[goes(&o.shoes, "To do", "Drying", &pairs(&[1]))])
        .await;
    let out = [release_because(&pairs(&[1]), "In a hurry")];
    let out = o.marked(1, &out).await;
    o.marked(1, &[goes(&o.shoes, "To do", "Ready", &pairs(&[2, 3]))])
        .await;
    let silent = json!({ "step": "undo", "undoes": { "id": out } });
    o.refused(1, &[silent], "invalid").await;
    o.asked(1, &[undo(out, None)]).await;
    let steps = o.steps_in(&o.shoes, 1).await;
    assert_eq!(steps, ["Drying", "Ready", "Ready"]);
}

#[laravel::test]
async fn f028_as4_10_what_is_ready_needs_no_reason(app: Application) {
    let o = Orders::on(&app).await;
    three(&o, 1, &[1]).await;
    let rest = goes(&o.shoes, "To do", "Cleaning", &pairs(&[2, 3]));
    o.marked(1, &[rest]).await;
    o.asked(1, &[release(&pairs(&[1]))]).await;
    let steps = o.steps_in(&o.shoes, 1).await;
    assert_eq!(steps, ["out", "Cleaning", "Cleaning"]);
    o.refused(1, &[step("released")], "reason_needed").await;
}

#[laravel::test]
async fn f028_as4_11_a_single_thing_is_released_as_before(app: Application) {
    let o = Orders::on(&app).await;
    o.sold(1, &[o.pairs(1)]).await;
    o.marked(1, &[goes(&o.shoes, "To do", "Ready", &pairs(&[1]))])
        .await;
    let page = o.owner(1, &[step("released")]).await;
    page.flash("step.text", "1 was released");
    assert_eq!(stage(1).await, Stage::Released);
}

#[laravel::test]
async fn f028_fr016_an_item_goes_out_once(app: Application) {
    let o = Orders::on(&app).await;
    three(&o, 1, &[1, 2, 3]).await;
    let one = [release(&pairs(&[1]))];
    o.marked(1, &one).await;
    let answer = o.refused(1, &one, "already_released").await;
    let ana = o.kit().pos.ana.username.as_str();
    assert_eq!(answer["released"]["by"], ana);
    // The other tablet released it too, without a connection: kept, and nothing changes.
    o.marked(1, &one).await;
    assert_eq!(order(1).await.now.releases.len(), 1);
    // Of these two, one is still there.
    o.marked(1, &[release(&pairs(&[1, 2]))]).await;
    let releases = order(1).await.now.releases;
    assert_eq!(releases[1].things.len(), 1);
    assert_eq!(o.left(1).await, 1);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f028_fr015_the_form_from_before_releases_all_that_is_left(app: Application) {
    let o = Orders::on(&app).await;
    let sale = o.sold(1, &[o.washes(1), o.pairs(2)]).await;
    let shoe = release_because(&[item(2, 1)], "In a hurry");
    let shoe = o.marked(1, &[shoe]).await;
    let sent = async |step: Value| {
        let (seq, ms) = o.next();
        let record = o.f.ana.record(seq, "queue", ms, marks(sale, &[step]));
        assert_eq!(outcomes(&app, &[record]).await, ["stored"]);
        seq
    };
    let all = sent(because("released", "She takes it all")).await;
    let state = order(1).await;
    assert_eq!(state.now.stage, Stage::Released);
    assert_eq!(state.now.releases[1].things.len(), 2);
    sent(json!({ "step": "undo", "undoes": { "key": key(all) }, "reason": "Not yet" })).await;
    let releases = order(1).await.now.releases;
    let stand: Vec<_> = releases.iter().map(|r| r.entry).collect();
    assert_eq!(stand, [shoe]);
}

#[laravel::test]
async fn f028_fr017_a_partly_released_order_that_is_voided_leaves(app: Application) {
    let o = Orders::on(&app).await;
    three(&o, 1, &[1]).await;
    app.travel(1.hours());
    o.asked(1, &[release(&pairs(&[1]))]).await;
    let sale = order(1).await.sale;
    let made = Made::at(now_ms());
    void_requests::request(&o.kit().pos.owner, &sale, "Wrong order", None, &made)
        .await
        .unwrap();
    let state = order(1).await;
    assert_eq!(state.void, SaleState::Voided);
    assert_eq!(state.now.releases.len(), 1, "its release stays");
    assert_eq!(o.row("orders", 1).await, None);
    assert_history_agrees().await;
}

/// The search on the page finds what was released in the last 30 days (014 FR-030).
#[laravel::test]
async fn f028_fr022_the_30_days_count_from_the_last_release(app: Application) {
    let o = Orders::on(&app).await;
    let day = 24 * 60 * MINUTE;
    for number in 1..=2 {
        three(&o, number, &[1, 2, 3]).await;
        o.asked(number, &[release(&pairs(&[1]))]).await;
    }
    o.asked(1, &[step("released")]).await;
    crate::f003_common::sql::accepted("DROP TRIGGER queue_entries_no_update").await;
    let now = o.page().await.prop("server_now_ms").unwrap().clone();
    let now = now.as_i64().unwrap();
    // The first pair of both left 40 days ago; the others of order 1 left 29 days ago.
    let when = async |number: i64, no: usize, ms: i64| {
        let id = order(number).await.now.releases[no].entry;
        crate::f003_common::sql::accepted(&format!(
            "UPDATE queue_entries SET ts_ms = {ms} WHERE id = '{id}'"
        ))
        .await;
    };
    when(1, 1, now - 29 * day).await;
    when(1, 0, now - 40 * day).await;
    let page = o.page().await;
    page.has_count("orders", 1).equals("orders.0.number", 2);
    let found = page.reload_only(&["released"]).await;
    found
        .has_count("released", 1)
        .equals("released.0.number", 1);
    when(1, 1, now - 31 * day).await;
    let page = o.page().await;
    let found = page.reload_only(&["released"]).await;
    found.has_count("released", 0);
}

/// The other wash of the order is still in the shop.
#[laravel::test]
async fn f028_fr015_what_is_added_to_a_wash_that_is_out_is_out_with_it(app: Application) {
    let o = Orders::on(&app).await;
    let ironing = &o.f.sells.ironing;
    o.offers(&[ironing]).await;
    let sold = o.sold(1, &[o.washes(2)]).await;
    o.marked(1, &[release(&[load("washer", 1)])]).await;
    o.adds(sold, ironing, Some(&o.ironing)).await;
    let state = order(1).await;
    assert_eq!(state.added.len(), 1);
    assert!(state.now.queues.is_empty(), "{:?}", state.now.queues);
    assert_eq!(o.left(1).await, 1, "only the other wash");
    assert_history_agrees().await;
}
