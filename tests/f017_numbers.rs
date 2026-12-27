//! A tablet's numbers after the data was built again (017 US3): of its records, which go on from the
//! last one received before, and of the orders it still has to give.

use crate::f013_common;

use app::actions::{order_numbers, phone_records};
use app::models::{OrderNumber, Phone};
use app::support::now_ms;
use f013_common::f010::{Kit, api_get, kit};
use f013_common::{Signed, contact, only, opening, send, sign_in};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

const MINUTE: i64 = 60_000;

/// The kit after a rebuild: its tablet had sent 40 records.
async fn rebuilt() -> Kit {
    let kit = kit().await;
    update!(Phone::query().filter(Phone::id.eq(kit.phone.id)) { records_before: 40 })
        .await
        .unwrap();
    kit
}

fn stock_in(kit: &Kit, ana: &Signed, seq: i64) -> Value {
    let lines = json!([{ "item_id": kit.product.id, "quantity": 1 }]);
    let data = json!({ "type": "stock_in", "lines": lines });
    ana.record(seq, "stock", now_ms() - (100 - seq) * MINUTE, data)
}

async fn assert_missing(app: &Application, kit: &Kit, expected: &[(i64, i64)]) {
    let page = app
        .get(format!("/shops/{}/devices", kit.pos.shop.id))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia();
    let missing = page.prop("phones.0.missing").unwrap().as_array().unwrap();
    let missing: Vec<_> = missing
        .iter()
        .map(|m| (m["first"].as_i64().unwrap(), m["last"].as_i64().unwrap()))
        .collect();
    assert_eq!(missing, expected);
}

#[laravel::test]
async fn f017_as3_7_the_next_record_is_stored_and_nothing_before_it_is_missing(app: Application) {
    let kit = rebuilt().await;
    let ana = sign_in(&app, "ana").await;
    app.travel(2.hours());

    let answer = send(&app, &[stock_in(&kit, &ana, 41)]).await;

    only(&answer, "stored");
    answer.assert_json_path("through", json!(41));
    assert_missing(&app, &kit, &[]).await;
}

#[laravel::test]
async fn f017_as3_7_a_number_that_is_skipped_after_it_is_still_missing(app: Application) {
    let kit = rebuilt().await;
    let ana = sign_in(&app, "ana").await;
    app.travel(2.hours());

    send(&app, &[41, 42, 44].map(|seq| stock_in(&kit, &ana, seq)))
        .await
        .assert_ok();

    assert_missing(&app, &kit, &[(43, 43)]).await;
}

/// It was missing before the rebuild too, and was named to the owner then.
#[laravel::test]
async fn f017_as3_7_a_record_from_before_that_arrives_late_makes_no_new_gap(app: Application) {
    let kit = rebuilt().await;
    let ana = sign_in(&app, "ana").await;
    app.travel(2.hours());

    let late = send(&app, &[stock_in(&kit, &ana, 38)]).await;

    only(&late, "stored");
    late.assert_json_path("through", json!(40));
    assert_missing(&app, &kit, &[]).await;
    send(&app, &[stock_in(&kit, &ana, 42)]).await.assert_ok();
    assert_missing(&app, &kit, &[(41, 41)]).await;
}

#[laravel::test]
async fn f017_as3_7_the_tablet_is_told_the_last_number_from_before(app: Application) {
    rebuilt().await;
    let ana = sign_in(&app, "ana").await;

    contact(&app, true, 0, Some(ana.sign_in))
        .await
        .assert_json_path("through", json!(40));
    api_get(&app, "/shifts/current", &ana.token)
        .await
        .assert_header("x-wattlark-through", "40");
}

#[laravel::test]
async fn f017_as3_7_order_numbers_go_on_after_the_last_one_given(app: Application) {
    let kit = rebuilt().await;
    let given_ms = now_ms();
    let numbers = [
        (7, Some(kit.phone.id), 0),
        (8, Some(kit.phone.id), 0),
        (31, None, 1),
    ];
    for (number, phone_id, later) in numbers {
        create!(OrderNumber {
            shop_id: kit.pos.shop.id,
            number,
            phone_id,
            given_ms: given_ms + later,
        })
        .await
        .unwrap();
    }
    let ana = sign_in(&app, "ana").await;
    app.travel(2.hours());

    let now = order_numbers::give(&Phone::find_or_fail(kit.phone.id).await.unwrap(), now_ms())
        .await
        .unwrap();
    assert_eq!(now[..4], [7, 8, 32, 33]);

    let made = now_ms() - MINUTE;
    let sale = json!({
        "shift": { "key": f013_common::key(41) }, "payment": "cash", "order_number": 8,
        "lines": [{ "item_id": kit.pos.wash.id, "quantity": 1, "shown_minor": 6_000 }],
    });
    let sent = [
        ana.record(41, "shift_open", made, opening()),
        ana.record(42, "sale", made + 1, sale),
    ];
    let answer = send(&app, &sent).await;
    let results = answer.json()["results"].clone();
    assert_eq!(results[1]["result"], "stored", "{results}");
    assert_eq!(phone_records::last_seq(kit.phone.id).await.unwrap(), 42);
}
