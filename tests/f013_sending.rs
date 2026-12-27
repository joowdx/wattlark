//! 013 US3: what waited on a tablet is stored once, as it was made, whatever changed since.

use crate::f013_common;

use app::actions::catalogue_items::{self, ItemChanges};
use app::actions::machines;
use app::models::{CatalogueItem, PhoneRecord, Sale, SaleLine, StockEntry};
use app::support::{Money, now_ms};
use f013_common::f010::{Kit, kit};
use f013_common::{key, send, sign_in};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

const MINUTE: i64 = 60_000;

fn opening() -> Value {
    json!({ "opening_float_minor": 50_000 })
}

/// `sale` with `number` on its bag.
fn numbered(number: i64, mut sale: Value) -> Value {
    sale["order_number"] = json!(number);
    sale
}

/// One wash for 6,000 and two sachets for 1,500 each, in the shift of record 1.
fn sale(kit: &Kit) -> Value {
    json!({
        "shift": { "key": key(1) },
        "order_number": 1,
        "payment": "cash",
        "lines": [
            { "item_id": kit.pos.wash.id, "quantity": 1,
              "shown_minor": 6_000 },
            { "item_id": kit.product.id, "quantity": 2, "shown_minor": 1_500 },
        ],
    })
}

fn results(body: &Value) -> Vec<&str> {
    let results = body["results"].as_array().unwrap().iter();
    results.map(|r| r["result"].as_str().unwrap()).collect()
}

async fn change(kit: &Kit, item: &CatalogueItem, price: Option<i64>, active: Option<bool>) {
    let changes = ItemChanges {
        price: price.map(Money),
        active,
        ..ItemChanges::default()
    };
    catalogue_items::update(kit.pos.owner.id, item, changes, now_ms())
        .await
        .unwrap();
}

async fn only_sale() -> (Sale, Vec<SaleLine>) {
    let sales = Sale::query().get().await.unwrap();
    assert_eq!(sales.len(), 1);
    let lines = SaleLine::query()
        .filter(SaleLine::sale_id.eq(sales[0].id))
        .order_by(SaleLine::line_no)
        .get()
        .await
        .unwrap();
    (sales.into_iter().next().unwrap(), lines)
}

#[laravel::test]
async fn f013_as3_2_a_record_whose_answer_was_lost_is_there_once(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    app.travel(60.minutes());
    let from = now_ms() - 40 * MINUTE;
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, sale(&kit)),
    ];
    let first = send(&app, &sent).await.json();
    assert_eq!(results(&first), ["stored", "stored"], "{first}");

    // The answer never came, so the app sends both again, with one made meanwhile.
    app.travel(1.minutes());
    let again = [
        sent[0].clone(),
        sent[1].clone(),
        ana.record(3, "sale", from + 2 * MINUTE, numbered(2, sale(&kit))),
    ];
    let second = send(&app, &again).await.json();
    assert_eq!(results(&second), ["stored"; 3], "{second}");
    assert_eq!(
        second["results"][1]["body"]["id"],
        first["results"][1]["body"]["id"]
    );
    assert_eq!(second["through"], 3);
    assert_eq!(Sale::query().count().await.unwrap(), 2);
    assert_eq!(PhoneRecord::query().count().await.unwrap(), 3);
    assert_eq!(StockEntry::on_hand(kit.product.id).await.unwrap(), 20);
}

#[laravel::test]
async fn f013_as3_4_a_sale_at_the_old_price_is_stored_at_what_was_paid(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    app.travel(10.minutes());
    change(&kit, &kit.pos.wash, Some(7_500), None).await;
    change(&kit, &kit.product, Some(1_000), None).await;
    app.travel(50.minutes());
    // Made half an hour after the change; the tablet still showed the old prices.
    let from = now_ms() - 20 * MINUTE;
    let body = send(
        &app,
        &[
            ana.record(1, "shift_open", from, opening()),
            ana.record(2, "sale", from + MINUTE, sale(&kit)),
        ],
    )
    .await
    .json();
    assert_eq!(results(&body), ["stored", "stored"], "{body}");
    let (sale, lines) = only_sale().await;
    assert_eq!(sale.total_minor, 9_000);
    assert_eq!(sale.ts_ms, from + MINUTE);
    let paid: Vec<_> = lines
        .iter()
        .map(|l| (l.unit_price_minor, l.line_total_minor))
        .collect();
    assert_eq!(paid, [(6_000, 6_000), (1_500, 3_000)]);
}

#[laravel::test]
async fn f013_as3_5_a_sale_of_a_retired_item_on_a_retired_machine_is_stored(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    app.travel(10.minutes());
    change(&kit, &kit.pos.wash, None, Some(false)).await;
    change(&kit, &kit.product, None, Some(false)).await;
    let washer = kit.pos.washer.clone();
    let retired = machines::MachineChanges {
        active: Some(false),
        ..machines::MachineChanges::default()
    };
    machines::update(kit.pos.owner.id, washer, retired)
        .await
        .unwrap();
    app.travel(50.minutes());
    let from = now_ms() - 20 * MINUTE;
    let stock =
        json!({ "type": "stock_in", "lines": [{ "item_id": kit.product.id, "quantity": 5 }] });
    let body = send(
        &app,
        &[
            ana.record(1, "shift_open", from, opening()),
            ana.record(2, "sale", from + MINUTE, sale(&kit)),
            ana.record(3, "stock", from + 2 * MINUTE, stock),
        ],
    )
    .await
    .json();
    assert_eq!(results(&body), ["stored"; 3], "{body}");
    let (sale, lines) = only_sale().await;
    assert_eq!(sale.total_minor, 9_000);
    assert_eq!(lines[0].item_id, kit.pos.wash.id);
    assert_eq!(StockEntry::on_hand(kit.product.id).await.unwrap(), 27);
}

#[laravel::test]
async fn f013_as3_7_one_that_is_held_stops_none_after_it(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    app.travel(60.minutes());
    let from = now_ms() - 40 * MINUTE;
    let mut wrong = sale(&kit);
    wrong["lines"][0]["shown_minor"] = json!(1);
    let body = send(
        &app,
        &[
            ana.record(1, "shift_open", from, opening()),
            ana.record(2, "sale", from + MINUTE, wrong),
            ana.record(3, "sale", from + 2 * MINUTE, sale(&kit)),
        ],
    )
    .await
    .json();
    assert_eq!(results(&body), ["stored", "held", "stored"], "{body}");
    assert_eq!(body["through"], 3);
    let (sale, _) = only_sale().await;
    assert_eq!(sale.submit_key, key(3));
}
