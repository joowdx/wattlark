//! 013 data-model.md "Worked out when read": the numbers of a tablet that never arrived, on the
//! owner's page of phones.

use crate::f013_common;

use app::support::now_ms;
use f013_common::f010::{Kit, kit};
use f013_common::{Signed, ask, only, send, sign_in};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

const MINUTE: i64 = 60_000;

/// One sachet arrives, made `seq` minutes after `from`.
fn stock_in(kit: &Kit, ana: &Signed, seq: i64, from: i64) -> Value {
    let lines = json!([{ "item_id": kit.product.id, "quantity": 1 }]);
    let data = json!({ "type": "stock_in", "lines": lines });
    ana.record(seq, "stock", from + seq * MINUTE, data)
}

async fn send_all(app: &Application, kit: &Kit, ana: &Signed, seqs: &[i64], from: i64) {
    let records: Vec<Value> = seqs.iter().map(|s| stock_in(kit, ana, *s, from)).collect();
    send(app, &records).await.assert_ok();
}

async fn assert_missing(app: &Application, kit: &Kit, expected: Value) {
    app.get(format!("/shops/{}/devices", kit.pos.shop.id))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
        .component("Phones")
        .has_count("phones", 1)
        .equals("phones.0.missing", expected);
}

#[laravel::test]
async fn f013_as5_6_the_owner_is_told_which_number_is_missing(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    app.travel(60.minutes());
    let from = now_ms() - 30 * MINUTE;
    assert_missing(&app, &kit, json!([])).await;

    send_all(&app, &kit, &ana, &[1, 2, 4, 5], from).await;

    let third = json!({
        "first": 3, "last": 3, "after_ms": from + 2 * MINUTE, "before_ms": from + 4 * MINUTE,
    });
    assert_missing(&app, &kit, json!([third])).await;
}

#[laravel::test]
async fn f013_as5_6_every_gap_is_named_also_before_the_first_that_arrived(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    app.travel(60.minutes());
    let from = now_ms() - 30 * MINUTE;

    send_all(&app, &kit, &ana, &[3, 7], from).await;

    let expected = json!([
        { "first": 1, "last": 2, "after_ms": null, "before_ms": from + 3 * MINUTE },
        { "first": 4, "last": 6, "after_ms": from + 3 * MINUTE, "before_ms": from + 7 * MINUTE },
    ]);
    assert_missing(&app, &kit, expected).await;
}

#[laravel::test]
async fn f013_a_missing_number_that_arrives_later_is_no_longer_reported(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    app.travel(60.minutes());
    let from = now_ms() - 30 * MINUTE;
    send_all(&app, &kit, &ana, &[1, 4], from).await;

    send_all(&app, &kit, &ana, &[2], from).await;
    let third = json!({
        "first": 3, "last": 3, "after_ms": from + 2 * MINUTE, "before_ms": from + 4 * MINUTE,
    });
    assert_missing(&app, &kit, json!([third])).await;

    send_all(&app, &kit, &ana, &[3], from).await;
    assert_missing(&app, &kit, json!([])).await;
}

#[laravel::test]
async fn f013_a_number_freed_by_a_refusal_and_used_again_is_not_reported(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    app.travel(60.minutes());
    let from = now_ms() - 30 * MINUTE;
    let first = stock_in(&kit, &ana, 1, from);
    only(&ask(&app, &ana.token, &first).await, "stored");

    let machine =
        json!({ "type": "stock_in", "lines": [{ "item_id": kit.pos.wash.id, "quantity": 1 }] });
    let bad = ana.record(2, "stock", now_ms(), machine);
    only(&ask(&app, &ana.token, &bad).await, "refused");
    assert_missing(&app, &kit, json!([])).await;

    send_all(&app, &kit, &ana, &[2, 3], from).await;
    assert_missing(&app, &kit, json!([])).await;
}
