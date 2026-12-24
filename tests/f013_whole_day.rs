//! 013 SC-001: a whole day made without the server arrives in one delivery and is complete.

mod f013_common;

use app::models::{Sale, Shift, StockEntry, VoidRequest};
use app::support::now_ms;
use f013_common::f010::kit;
use f013_common::{key, send, sign_in};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

const MINUTE: i64 = 60_000;
const SALES: i64 = 100;

#[laravel::test]
async fn f013_sc001_a_whole_day_offline_arrives_in_one_delivery(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    let from = now_ms();
    app.travel(9.hours());
    let shift = json!({ "key": key(1) });
    let soap = kit.product.id;
    let sale = |soaps: i64| {
        json!({
            "shift": shift, "payment": "cash", "gcash_ref": null,
            "lines": [
                { "item_id": kit.pos.wash.id, "quantity": 1, "machine_id": kit.pos.washer.id,
                  "shown_minor": 6_000 },
                { "item_id": soap, "quantity": soaps, "machine_id": null, "shown_minor": 1_500 },
            ],
        })
    };
    let mut made: Vec<(&str, Value)> = vec![
        ("shift_open", json!({ "opening_float_minor": 50_000 })),
        (
            "stock",
            json!({ "type": "stock_in", "lines": [{ "item_id": soap, "quantity": 200 }] }),
        ),
    ];
    made.extend((0..SALES).map(|_| ("sale", sale(1))));
    made.push((
        "stock",
        json!({ "type": "count", "lines": [{ "item_id": soap, "counted": 120 }] }),
    ));
    made.push((
        "void_request",
        json!({ "sale": { "key": key(3) }, "reason": "Wrong item" }),
    ));
    let expected = 50_000 + SALES * 7_500;
    made.push((
        "shift_close",
        json!({ "shift": shift, "counted_minor": expected }),
    ));
    let records: Vec<Value> = (1..)
        .zip(made)
        .map(|(seq, (kind, data))| ana.record(seq, kind, from + seq * 5 * MINUTE, data))
        .collect();

    // As the app does it: 50 at a time, one after the other.
    let mut results: Vec<Value> = vec![];
    for part in records.chunks(50) {
        let response = send(&app, part).await;
        response.assert_status(200);
        results.extend(response.json()["results"].as_array().unwrap().clone());
    }
    assert_eq!(results.len(), records.len());
    let other: Vec<_> = results.iter().filter(|r| r["result"] != "stored").collect();
    assert!(other.is_empty(), "{other:?}");

    let shift = Shift::query().first().await.unwrap().unwrap();
    assert_eq!(shift.opened_by, kit.pos.ana.id);
    assert_eq!(shift.opened_ms, from + 5 * MINUTE);
    assert_eq!(
        shift.closed_ms,
        Some(from + records.len() as i64 * 5 * MINUTE)
    );
    let closed = results.last().unwrap();
    assert_eq!(closed["body"]["summary"]["expected_minor"], json!(expected));
    assert_eq!(closed["body"]["summary"]["difference_minor"], json!(0));

    let sales = Sale::query().get().await.unwrap();
    assert_eq!(sales.len() as i64, SALES);
    assert!(sales.iter().all(|s| s.shift_id == Some(shift.id)));
    let voided = VoidRequest::query().first().await.unwrap().unwrap();
    let voided = Sale::find_or_fail(voided.sale_id).await.unwrap();
    assert_eq!(voided.ts_ms, from + 3 * 5 * MINUTE);
    let pending = &closed["body"]["summary"]["pending_voids"];
    assert_eq!(*pending, json!([voided.id]));
    assert_eq!(StockEntry::on_hand(soap).await.unwrap(), 120);
}
