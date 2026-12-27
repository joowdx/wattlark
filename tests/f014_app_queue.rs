//! 014 US6: what the app reads to work from its own copy: the queue, the released orders, and when
//! either changed (contracts/attendant-api.md).

use crate::f014_tablet;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::models::{
    CatalogueItem, IDLE_LIMIT_MS, ItemKind, Order, OrderNumber, Payment, PhoneSession, QueueEntry,
    QueueStep, Sale, SaleLine, SaleName,
};
use app::support::{now_ms, transaction};
use f014_tablet::f010::api_get;
use f014_tablet::f013::{contact, shift_of};
use f014_tablet::*;
use laravel::db;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const DAY: i64 = 86_400_000;

async fn queue(app: &Application, token: &str) -> Value {
    let response = api_get(app, "/queue", token).await;
    response.assert_status(200);
    response.json()
}

/// A wash and a dry, neither in a package.
fn bought(kit: &Kit) -> Value {
    let one = |line: i64, item: &CatalogueItem| {
        json!({
            "line": line, "part": null, "asks_photo": "no",
            "item_id": item.id, "kind": item.kind, "name": item.name, "variant": null, "quantity": 1, "package": null,
            "tracked": false, "queue_id": null, "photos": [], "no_photo": null, "change_waiting": false,
        })
    };
    json!([one(1, &kit.pos.wash), one(2, &kit.pos.dry)])
}

async fn released(app: &Application, token: &str) -> Value {
    let response = api_get(app, "/released-orders", token).await;
    response.assert_status(200);
    response.json()
}

/// Ana's order 1 of a wash and a dry, sold a minute after the shift opened.
async fn sold(app: &Application, later: bool) -> (Kit, Signed, i64) {
    let (kit, ana, from) = hour(app).await;
    let mut sale = laundry(&kit, 1, 1, 1, 1);
    if later {
        sale["payment"] = json!("later");
    }
    let mut sale = ana.record(2, "sale", from + MINUTE, sale);
    sale["name"] = json!("Mrs. Reyes");
    let records = [ana.record(1, "shift_open", from, opening()), sale];
    assert_eq!(outcomes(app, &records).await, ["stored", "stored"]);
    (kit, ana, from + MINUTE)
}

#[laravel::test]
async fn f014_as6_1_the_queue_has_each_order_with_its_steps(app: Application) {
    let (kit, ana, sold_ms) = sold(&app, false).await;
    let put = marks(2, &[put_in("washer", 1, kit.pos.washer.id)]);
    let marked = [ana.record(3, "queue", sold_ms + MINUTE, put)];
    assert_eq!(outcomes(&app, &marked).await, ["stored"]);

    let state = order(1).await;
    let body = queue(&app, &ana.token).await;
    assert!(body["revision"].is_i64());
    assert_eq!(
        body["orders"],
        json!([{
            "id": state.order.id, "sale_id": state.sale.id, "key": key(2),
            "number": 1, "name": "Mrs. Reyes",
            "sold_ms": sold_ms, "items": bought(&kit),
            "entries": [{
                "id": state.entries[0].id, "key": state.entries[0].submit_key,
                "step": "named", "ts_ms": sold_ms,
            }, {
                "id": state.entries[1].id, "key": key(3), "step": "put_in",
                "run": { "kind": "washer", "no": 1 },
                "machine": { "id": kit.pos.washer.id, "name": "Washer 1" },
                "ts_ms": sold_ms + MINUTE,
            }],
            // No meter says what the machine does.
            "machines": [{
                "run": { "kind": "washer", "no": 1 },
                "id": kit.pos.washer.id, "since_ms": sold_ms + MINUTE, "again": false,
            }],
            "sales": [{
                "id": state.sale.id, "key": key(2), "total_minor": 11_000, "paid": true, "voided": false,
            }],
        }])
    );
}

#[laravel::test]
async fn f014_fr015_only_what_is_owed_is_sent(app: Application) {
    let (_kit, ana, _) = sold(&app, true).await;
    let body = queue(&app, &ana.token).await;
    assert_eq!(body["orders"][0]["owed_minor"], 11_000);
    let sent = body.to_string();
    // Each sale of an order has its total since 024, for the void of one that was added.
    for word in ["ana", "gcash", "price", "payment", "amount"] {
        assert!(!sent.to_lowercase().contains(word), "{word}: {sent}");
    }
}

#[laravel::test]
async fn f014_fr014_an_attendant_without_a_shift_reads_the_queue(app: Application) {
    let (kit, ana, ben, from) = hour_of_two(&app, "ben").await;
    let records = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, laundry(&kit, 1, 1, 1, 0)),
    ];
    assert_eq!(outcomes(&app, &records).await, ["stored", "stored"]);
    let read = queue(&app, &ben.token).await;
    assert_eq!(read["orders"][0]["number"], 1);
    // The sale's record key means nothing to another tablet.
    assert_eq!(read["orders"][0].get("key"), None);
    assert_eq!(released(&app, &ben.token).await["orders"], json!([]));
    api_get(&app, "/queue", "no-such-token")
        .await
        .assert_status(401);
}

#[laravel::test]
async fn f014_as6_1_reading_the_queue_does_not_count_as_use(app: Application) {
    let (_kit, ana, _) = sold(&app, false).await;
    let nearly = now_ms() - IDLE_LIMIT_MS + 5 * MINUTE;
    update!(PhoneSession::query() {
        last_active_ms: nearly
    })
    .await
    .unwrap();
    queue(&app, &ana.token).await;
    released(&app, &ana.token).await;
    let session = PhoneSession::by_token(&ana.token).await.unwrap().unwrap();
    assert_eq!(session.last_active_ms, nearly);
}

#[laravel::test]
async fn f014_fr016_a_released_order_tells_who_gave_it_back(app: Application) {
    let (_kit, ana, sold_ms) = sold(&app, false).await;
    let early = because("released", "She wants it wet");
    let marked = [ana.record(3, "queue", sold_ms + MINUTE, marks(2, &[early]))];
    assert_eq!(outcomes(&app, &marked).await, ["stored"]);
    assert_eq!(queue(&app, &ana.token).await["orders"], json!([]));
    let body = released(&app, &ana.token).await;
    assert!(body["released_revision"].is_i64());
    let order = &body["orders"][0];
    assert_eq!(order["name"], "Mrs. Reyes");
    assert_eq!(order["entries"][0].get("by"), None);
    assert_eq!(order["entries"][1]["by"], "ana");
    assert_eq!(order["entries"][1]["reason"], "She wants it wet");
    assert_eq!(order.get("machines"), None);
}

#[laravel::test]
async fn f014_as6_1_a_contact_tells_which_list_changed(app: Application) {
    let (kit, ana, sold_ms) = sold(&app, false).await;
    let revisions = async || {
        let answer = contact(&app, true, 0, Some(ana.sign_in)).await.json();
        ["queue_revision", "released_revision"].map(|field| answer[field].as_i64().unwrap())
    };
    let [queued, gone] = revisions().await;
    assert_eq!(queue(&app, &ana.token).await["revision"], queued);
    assert_eq!(released(&app, &ana.token).await["released_revision"], gone);

    let put = marks(2, &[put_in("washer", 1, kit.pos.washer.id)]);
    let marked = [ana.record(3, "queue", sold_ms + MINUTE, put)];
    outcomes(&app, &marked).await;
    let [after, gone_after] = revisions().await;
    assert!(after > queued);
    assert_eq!(gone_after, gone);

    let release = marks(2, &[step("released")]);
    let marked = [ana.record(4, "queue", sold_ms + 2 * MINUTE, release)];
    outcomes(&app, &marked).await;
    let [last, gone_last] = revisions().await;
    assert!(last > after);
    assert!(gone_last > gone);
}

/// Orders of one wash with `numbers`, each sold and released in its own minute from `from_ms` on.
async fn many_released(kit: &Kit, numbers: std::ops::Range<i64>, from_ms: i64) {
    let shift = shift_of(1).await;
    transaction::write(async || {
        for number in numbers.clone() {
            let ts_ms = from_ms + number * MINUTE;
            let sale = create!(Sale {
                shop_id: kit.pos.shop.id,
                shift_id: Some(shift.id),
                recorded_by: kit.pos.ana.id,
                ts_ms,
                arrived_ms: ts_ms,
                time_certain: true,
                payment: Payment::Cash,
                total_minor: 6_000,
                submit_key: laravel::str::random(20),
                phone_id: Some(kit.phone.id),
            })
            .await?;
            create!(SaleLine {
                shop_id: sale.shop_id,
                sale_id: sale.id,
                line_no: 1,
                item_id: kit.pos.wash.id,
                item_name: "Wash",
                item_kind: ItemKind::Washer,
                quantity: 1,
                unit_price_minor: 6_000,
                line_total_minor: 6_000,
            })
            .await?;
            let given = create!(OrderNumber {
                shop_id: sale.shop_id,
                number,
                phone_id: Some(kit.phone.id),
                given_ms: ts_ms,
            })
            .await?;
            let order = create!(Order {
                shop_id: sale.shop_id,
                sale_id: sale.id,
                number_id: given.id,
                number,
            })
            .await?;
            create!(SaleName {
                sale_id: sale.id,
                shop_id: order.shop_id,
                name: "Mrs. Reyes",
                ts_ms,
            })
            .await?;
            create!(QueueEntry {
                shop_id: order.shop_id,
                order_id: order.id,
                step: QueueStep::Released,
                reason: Some("She wants it wet".to_owned()),
                user_id: kit.pos.ana.id,
                ts_ms,
                arrived_ms: ts_ms,
                time_certain: true,
                phone_id: Some(kit.phone.id),
                submit_key: laravel::str::random(20),
                position: 1,
            })
            .await?;
        }
        Ok(())
    })
    .await
    .unwrap();
}

#[laravel::test]
async fn f014_fr017_a_month_of_released_orders_takes_a_fixed_number_of_queries(app: Application) {
    let (kit, ana, _) = sold(&app, false).await;
    let count = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&count);
    db::listen(move |_| {
        seen.fetch_add(1, Ordering::SeqCst);
    });
    let read = async || {
        let before = count.load(Ordering::SeqCst);
        let orders = released(&app, &ana.token).await["orders"]
            .as_array()
            .unwrap()
            .len();
        (orders, count.load(Ordering::SeqCst) - before)
    };
    many_released(&kit, 1_000..1_003, now_ms() - 40 * DAY).await;
    many_released(&kit, 1_010..1_020, now_ms() - 20 * DAY).await;
    let (few, queries) = read().await;
    assert_eq!(few, 10);
    many_released(&kit, 2_000..3_490, now_ms() - 10 * DAY).await;
    assert_eq!(read().await, (1_500, queries));
}
