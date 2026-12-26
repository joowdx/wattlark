//! 024 US8: what is added to an order that is in the queue is a sale of its own.

mod f024_common;

use app::models::{
    AdditionReason, Asks, CatalogueItem, Order, OrderAddition, Payment, QueueStep, Sale, SaleAddOn,
    Shift, SoldAs, StockEntry,
};
use app::services::order_replay::Stage;
use app::services::{phone_ledger, sales_ledger, stock_ledger};
use app::support::{now_ms, shop_time};
use f024_common::additions::*;
use f024_common::f018::f014::f010::f003::queue::Step;
use f024_common::f018::f014::f010::f003::voids::{decide, latest_request, request_void};
use f024_common::f018::f014::f010::f003::{count, last_entry, last_sale};
use f024_common::f018::f014::f010::{record, refused, sign_in, stored};
use f024_common::f018::f014::f013::by_gcash;
use f024_common::f018::f014::{Kit, MINUTE, Signed, hour, key, opening, outcomes, stage};
use f024_common::f018::{ON_HAND, line};
use f024_common::f021::asking;
use f024_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Ana's order of two Deep Cleaning, the second with Sole Unyellowing.
async fn in_the_queue(app: &Application) -> (Kit, Care, String, Order) {
    let (kit, care, token) = Box::pin(selling(app)).await;
    let order = sold_later(app, &token, &[pairs(&care)]).await;
    (kit, care, token, order)
}

async fn releases(order: &Order) {
    let sale = Sale::find_or_fail(order.sale_id).await.unwrap();
    let step = Step {
        reason: Some("Came early"),
        ..Step::new(QueueStep::Released)
    };
    step.save(&sale, order, now_ms()).await;
}

async fn voids(app: &Application, kit: &Kit, sale: &Sale) {
    request_void(app, &kit.pos.owner, &kit.pos, sale, "Wrong item").await;
    let request = latest_request(sale).await;
    if request.decision().await.unwrap().is_none() {
        decide(app, &kit.pos, &request, "approve", "").await;
    }
}

async fn on_hand(kit: &Kit, item: &CatalogueItem) -> i64 {
    StockEntry::on_hand_all(kit.pos.shop.id).await.unwrap()[&item.id]
}

async fn ledgers_agree() {
    assert!(phone_ledger::check().await.unwrap().is_none());
    assert!(sales_ledger::check().await.unwrap().is_none());
    assert!(stock_ledger::check().await.unwrap().is_none());
}

#[laravel::test]
async fn f024_as8_1_the_owner_and_an_attendant_with_an_open_shift_can_add(app: Application) {
    let (kit, care, token, order) = in_the_queue(&app).await;
    let rush = taken(1, &care.rush, 1, RUSH);
    let form = form(&order, "cash", std::slice::from_ref(&rush)).await;
    let page = posts(&app, &kit, &order, &form).await;
    page.flash("success", "Added ₱100.00 to order 1. In ana's shift.");
    posts(&app, &kit, &order, &form).await;
    assert_eq!(count("order_additions").await, 1, "once per key");
    adds(&app, &token, &order, &[taken(2, &care.rush, 1, RUSH)]).await;

    let shift = Shift::open_in(kit.pos.shop.id).await.unwrap().unwrap();
    let closing = json!({ "counted_minor": 0 });
    stored(&app, &token, "shift_close", closing).await;
    let token = sign_in(&app, "ana").await;
    let mut late = adding(&order, &[taken(1, &care.laces, 1, LACES)]);
    late["shift"] = json!({ "id": shift.id });
    refused(&app, &token, "sale", late, "no_open_shift").await;
    let answer = app
        .post(format!("/orders/{}/additions", order.id))
        .acting_as(&kit.pos.ana)
        .json(&form)
        .await;
    assert!([302, 303, 403].contains(&answer.status().as_u16()));
    assert_eq!(count("order_additions").await, 2);
    ledgers_agree().await;
}

#[laravel::test]
async fn f024_as8_2_only_what_is_offered_now_at_the_price_of_now(app: Application) {
    let (kit, care, token, order) = in_the_queue(&app).await;
    let page_says = async |add_on: Value| {
        let form = form(&order, "later", std::slice::from_ref(&add_on)).await;
        let page = posts(&app, &kit, &order, &form).await;
        let body = refused(
            &app,
            &token,
            "sale",
            adding(&order, &[add_on]),
            "price_changed",
        )
        .await;
        let message = says(&page, "add_ons.0.item_id").unwrap();
        assert_eq!(body["message"], json!(message), "{body}");
        message
    };
    let again = page_says(taken(2, &care.sole, 1, SOLE)).await;
    let once = "Only one Sole Unyellowing can be taken with one Deep Cleaning.";
    assert_eq!(again, once, "the second has it");
    reprice(&kit, &care.sole, 16_000).await;
    let dearer = page_says(taken(1, &care.sole, 1, SOLE)).await;
    assert_eq!(dearer, "Sole Unyellowing is now ₱160.00.");
    offer(&kit, &care.deep, &[&care.sole]).await;
    let gone = page_says(taken(1, &care.water, 1, WATER)).await;
    assert_eq!(
        gone,
        "Water Repellent is no longer offered with Deep Cleaning."
    );
    assert_eq!(count("order_additions").await, 0);

    one_only(&kit, &care.sole, false).await;
    adds(&app, &token, &order, &[taken(2, &care.sole, 1, 16_000)]).await;
    sold_as(&kit, &care.sole, SoldAs::AddOn).await;
    adds(&app, &token, &order, &[taken(1, &care.sole, 1, 16_000)]).await;
    ledgers_agree().await;
}

#[laravel::test]
async fn f024_as8_3_it_is_paid_in_cash_by_gcash_or_later(app: Application) {
    let (kit, care, token, order) = in_the_queue(&app).await;
    let mut cash = adding(&order, &[taken(1, &care.laces, 2, LACES)]);
    cash["payment"] = json!("cash");
    stored(&app, &token, "sale", cash).await;
    let sale = last_sale().await;
    assert_eq!((sale.payment, sale.total_minor), (Payment::Cash, 16_000));
    let mut gcash = adding(&order, &[taken(1, &care.water, 1, WATER)]);
    by_gcash(&kit, &mut gcash, "1234567890123");
    stored(&app, &token, "sale", gcash).await;
    let sale = last_sale().await;
    assert_eq!((sale.payment, sale.total_minor), (Payment::Method, WATER));
    adds(&app, &token, &order, &[taken(1, &care.rush, 1, RUSH)]).await;
    assert_eq!(last_sale().await.payment, Payment::Later);
    ledgers_agree().await;
}

#[laravel::test]
async fn f024_as8_4_it_is_a_sale_of_its_own_and_the_first_does_not_change(app: Application) {
    let (kit, care, token, order) = in_the_queue(&app).await;
    let first = Sale::find_or_fail(order.sale_id).await.unwrap();
    let (numbers, orders) = (count("order_numbers").await, count("orders").await);
    let add_ons = [
        taken(1, &care.water, 1, WATER),
        taken(2, &care.laces, 1, LACES),
    ];
    let sale = adds(&app, &token, &order, &add_ons).await;
    let shift = Shift::open_in(kit.pos.shop.id).await.unwrap().unwrap();
    assert_eq!(sale.shift_id, Some(shift.id));
    assert_eq!(sale.recorded_by, kit.pos.ana.id);
    assert_eq!(sale.total_minor, WATER + LACES);
    let row = addition(&sale).await;
    assert_eq!((row.order_id, row.reason), (order.id, None));
    let of_sale = SaleAddOn::of([sale.id]).await.unwrap();
    let mut with: Vec<_> = of_sale.iter().map(|a| (a.piece, &a.item_name)).collect();
    with.sort();
    assert_eq!(with, [(1, &"Water Repellent".into()), (2, &"Laces".into())]);
    assert_eq!(count("sale_lines").await, 1);
    let still = Sale::find_or_fail(order.sale_id).await.unwrap();
    assert_eq!(still.total_minor, first.total_minor);
    assert_eq!(
        (count("order_numbers").await, count("orders").await),
        (numbers, orders)
    );
    let entry = last_entry(sale.id).await.data_json();
    assert_eq!(entry["order"], json!({ "id": order.id, "number": 1 }));
    assert_eq!(entry["add_ons"][0]["line_no"], 1);
    ledgers_agree().await;
}

#[laravel::test]
async fn f024_as8_4_what_no_page_and_no_app_can_send_is_refused(app: Application) {
    let (_, care, token, order) = in_the_queue(&app).await;
    let rush = taken(1, &care.rush, 1, RUSH);
    let bad = async |changes: Value| {
        let mut sale = adding(&order, std::slice::from_ref(&rush));
        for (field, value) in changes.as_object().unwrap() {
            sale[field] = value.clone();
        }
        let body = record(&app, &token, "sale", sale).await.json();
        let code = match &body["code"] {
            Value::Null => &body["results"][0]["body"]["code"],
            code => code,
        };
        assert_eq!(code, "invalid", "{changes}: {body}");
    };
    bad(json!({ "add_ons": [] })).await;
    bad(json!({ "order_number": 2 })).await;
    bad(json!({ "name": "Mrs. Reyes" })).await;
    bad(json!({ "lines": [line(&care.deep, 1, DEEP, &[])] })).await;
    bad(json!({ "add_ons": [to_line(2, rush.clone())] })).await;
    bad(json!({ "add_ons": [to_line(1, taken(3, &care.rush, 1, RUSH))] })).await;
    let twice = [to_line(1, rush.clone()), to_line(1, rush.clone())];
    bad(json!({ "add_ons": twice })).await;
    let many = vec![to_line(1, rush.clone()); 201];
    bad(json!({ "add_ons": many })).await;
    let alone = json!({ "order": null });
    bad(alone).await;
    let neither = json!({ "order": null, "add_ons": null });
    bad(neither).await;
    let mut unknown = adding(&order, &[rush]);
    unknown["order"] = json!({ "id": order.sale_id });
    refused(&app, &token, "sale", unknown, "not_found").await;
    assert_eq!(count("sales").await, 1);
}

#[laravel::test]
async fn f024_as8_4_nothing_is_added_to_a_product(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    let laces = line(&care.laces, 1, LACES, &[]);
    let order = sold_later(&app, &token, &[pairs(&care), laces]).await;
    let mut sale = adding(&order, &[]);
    sale["add_ons"] = json!([to_line(2, taken(1, &care.rush, 1, RUSH))]);
    refused(&app, &token, "sale", sale, "invalid").await;
    assert_eq!(on_hand(&kit, &care.laces).await, ON_HAND - 1);
}

#[laravel::test]
async fn f024_as8_7_what_was_ready_is_in_progress_again(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    asks(&kit, &care.rush, Asks::No, Asks::No, true).await;
    let order = sold_later(&app, &token, &[pairs(&care)]).await;
    let add = async |piece| {
        let rush = asking(taken(piece, &care.rush, 1, RUSH), "no", "no", true);
        adds(&app, &token, &order, &[rush]).await;
    };
    let sale = Sale::find_or_fail(order.sale_id).await.unwrap();
    add(1).await;
    assert_eq!(
        stage(order.number).await,
        Stage::ToDo,
        "a step before stays"
    );
    for step in [QueueStep::Started, QueueStep::Finished] {
        app.travel(1.minutes());
        Step::new(step).save(&sale, &order, now_ms()).await;
    }
    assert_eq!(stage(order.number).await, Stage::Ready);
    app.travel(1.minutes());
    add(2).await;
    assert_eq!(stage(order.number).await, Stage::InProgress);
}

#[laravel::test]
async fn f024_as8_8_a_product_leaves_the_stock(app: Application) {
    let (kit, care, token, order) = in_the_queue(&app).await;
    let answer = adding(&order, &[taken(1, &care.laces, 3, LACES)]);
    let answer = stored(&app, &token, "sale", answer).await;
    let left = ON_HAND - 3;
    assert_eq!(on_hand(&kit, &care.laces).await, left);
    assert_eq!(
        answer["on_hand"],
        json!({ care.laces.id.to_string(): left })
    );
    let more = [
        taken(1, &care.laces, left, LACES),
        taken(2, &care.laces, 1, LACES),
    ];
    refused(&app, &token, "sale", adding(&order, &more), "out_of_stock").await;
    assert_eq!(on_hand(&kit, &care.laces).await, left);
    ledgers_agree().await;
}

#[laravel::test]
async fn f024_as8_10_neither_a_photo_nor_a_name_is_asked(app: Application) {
    let (kit, care, token, order) = in_the_queue(&app).await;
    asks(&kit, &care.rush, Asks::Required, Asks::Required, true).await;
    let rush = |piece| {
        asking(
            taken(piece, &care.rush, 1, RUSH),
            "required",
            "required",
            true,
        )
    };
    let on_tablet = adds(&app, &token, &order, &[rush(1)]).await;
    let form = form(&order, "later", &[rush(2)]).await;
    posts(&app, &kit, &order, &form).await;
    for sale in [on_tablet, last_sale().await] {
        let add_on = &SaleAddOn::of([sale.id]).await.unwrap()[0];
        assert_eq!((add_on.asks_photo, add_on.no_photo), (Asks::No, None));
        assert!(add_on.tracked);
    }
    assert_eq!(count("order_additions").await, 2);
}

#[laravel::test]
async fn f024_as8_11_an_order_that_is_gone_is_refused_to_who_waits(app: Application) {
    let (kit, care, token, order) = in_the_queue(&app).await;
    let rush = [taken(1, &care.rush, 1, RUSH)];
    releases(&order).await;
    let body = refused(&app, &token, "sale", adding(&order, &rush), "released").await;
    assert_eq!(body["order"]["id"], json!(order.id));
    let form = form(&order, "later", &rush).await;
    posts(&app, &kit, &order, &form).await;

    let other = sold_later(&app, &token, &[pairs(&care)]).await;
    voids(&app, &kit, &last_sale().await).await;
    let body = refused(&app, &token, "sale", adding(&other, &rush), "voided").await;
    assert_eq!(body["order"]["id"], json!(other.id));
    assert_eq!(count("order_additions").await, 0);
}

/// Ana's order of record 2, made while her tablet had no connection.
struct Offline {
    kit: Kit,
    ana: Signed,
    care: Care,
    from: i64,
}

async fn offline(app: &Application) -> Offline {
    let (kit, ana, from) = hour(app).await;
    let care = care(&kit).await;
    let all = [&care.water, &care.sole, &care.laces, &care.rush];
    offer(&kit, &care.deep, &all).await;
    let offline = Offline {
        kit,
        ana,
        care,
        from,
    };
    let open = offline.ana.record(1, "shift_open", from, opening());
    assert_eq!(outcomes(app, &[open]).await, ["stored"]);
    offline
}

impl Offline {
    fn sale(&self, seq: i64) -> Value {
        let sale = json!({ "payment": "later", "lines": [pairs(&self.care)],
                           "shift": { "key": key(1) }, "order_number": seq });
        self.ana.record(seq, "sale", self.from + MINUTE, sale)
    }

    /// Adds `add_on` to the order of the sale of record `to`.
    fn adds(&self, seq: i64, to: i64, add_on: Value) -> Value {
        let sale = json!({ "payment": "later", "add_ons": [to_line(1, add_on)],
                           "shift": { "key": key(1) }, "order": { "key": key(to) } });
        let ms = self.from + 2 * MINUTE;
        self.ana.record(seq, "sale", ms, sale)
    }

    async fn reason(&self) -> Option<AdditionReason> {
        let rows = OrderAddition::query().get().await.unwrap();
        assert_eq!(rows.len(), 1);
        rows[0].reason
    }
}

#[laravel::test]
async fn f024_as8_11_offline_it_works_as_online(app: Application) {
    let o = Box::pin(offline(&app)).await;
    let rush = o.adds(3, 2, taken(1, &o.care.rush, 1, RUSH));
    let sent = outcomes(&app, &[o.sale(2), rush]).await;
    assert_eq!(sent, ["stored", "stored"]);
    assert_eq!(o.reason().await, None);
    assert_eq!(last_sale().await.ts_ms, o.from + 2 * MINUTE);
    ledgers_agree().await;
}

#[laravel::test]
async fn f024_as8_11_an_order_released_before_it_arrives_still_gets_it(app: Application) {
    let o = Box::pin(offline(&app)).await;
    assert_eq!(outcomes(&app, &[o.sale(2)]).await, ["stored"]);
    let order = Order::of_sale(last_sale().await.id).await.unwrap().unwrap();
    releases(&order).await;
    // Sole Unyellowing is there already, but the release comes first.
    let sole = o.adds(3, 2, taken(2, &o.care.sole, 1, SOLE));
    assert_eq!(outcomes(&app, &[sole]).await, ["stored"]);
    assert_eq!(o.reason().await, Some(AdditionReason::Released));
    ledgers_agree().await;
}

#[laravel::test]
async fn f024_as8_11_an_order_voided_before_it_arrives_still_gets_it(app: Application) {
    let o = Box::pin(offline(&app)).await;
    assert_eq!(outcomes(&app, &[o.sale(2)]).await, ["stored"]);
    let sale = last_sale().await;
    let order = Order::of_sale(sale.id).await.unwrap().unwrap();
    releases(&order).await;
    voids(&app, &o.kit, &sale).await;
    let rush = o.adds(3, 2, taken(1, &o.care.rush, 1, RUSH));
    assert_eq!(outcomes(&app, &[rush]).await, ["stored"]);
    assert_eq!(o.reason().await, Some(AdditionReason::Voided));
    ledgers_agree().await;
}

#[laravel::test]
async fn f024_as8_11_one_only_that_came_twice_is_kept(app: Application) {
    let o = Box::pin(offline(&app)).await;
    let sole = o.adds(3, 2, taken(2, &o.care.sole, 1, SOLE));
    assert_eq!(
        outcomes(&app, &[o.sale(2), sole]).await,
        ["stored", "stored"]
    );
    assert_eq!(o.reason().await, Some(AdditionReason::Repeated));
    ledgers_agree().await;
}

#[laravel::test]
async fn f024_as8_11_it_waits_for_the_order_that_is_held(app: Application) {
    let o = Box::pin(offline(&app)).await;
    let mut first = o.sale(2);
    first["data"]["lines"][0]["shown_minor"] = json!(1);
    let rush = o.adds(3, 2, taken(1, &o.care.rush, 1, RUSH));
    let sent = outcomes(&app, &[first, rush]).await;
    assert_eq!(sent, ["unknown_price", "waits_for_held"]);
    let page = owner_page(&app, &o.kit, "/held").await;
    let rows = page.prop("open").unwrap();
    let rows = rows.as_array().unwrap().iter();
    let held = rows.filter(|row| row["reason"] == "waits_for_held");
    let held = &held.collect::<Vec<_>>()[0]["content"];
    assert_eq!(held["type"], "sale", "{held}");
    assert_eq!(held["adds_to"], Value::Null);
    let add_on = &held["add_ons"][0];
    assert_eq!(add_on["item_name"], "Rush Service");
    assert_eq!(
        (&add_on["piece"], &add_on["with"]),
        (&json!(1), &Value::Null)
    );
    assert_eq!(held["total"]["minor"], RUSH);
}

#[laravel::test]
async fn f024_as8_11_a_held_one_names_its_order_and_what_was_wrong(app: Application) {
    let o = Box::pin(offline(&app)).await;
    let cheap = o.adds(3, 2, taken(1, &o.care.rush, 1, 1));
    let sent = outcomes(&app, &[o.sale(2), cheap]).await;
    assert_eq!(sent, ["stored", "unknown_price"]);
    let page = owner_page(&app, &o.kit, "/held").await;
    page.equals("open.0.content.adds_to.number", 2)
        .equals("open.0.content.add_ons.0.with", "Deep Cleaning")
        .equals("open.0.wrong_price.item", "Rush Service");
}

#[laravel::test]
async fn f024_as8_12_it_counts_in_item_totals_on_its_own_day(app: Application) {
    let (kit, care, token, order) = in_the_queue(&app).await;
    app.travel(24.hours());
    adds(&app, &token, &order, &[taken(1, &care.sole, 1, SOLE)]).await;
    let zone = &kit.pos.shop.time_zone;
    let day = &shop_time::local_text(now_ms(), zone).unwrap()[..10];
    let page = owner_page(&app, &kit, &format!("/items?from={day}&to={day}")).await;
    let rows = page.prop("rows").unwrap();
    let rows = rows.as_array().unwrap();
    let on_the_day = |item: &CatalogueItem| {
        let row = rows.iter().find(|row| row["item_id"] == json!(item.id));
        row.and_then(|row| row["quantity"].as_i64()).unwrap_or(0)
    };
    assert_eq!([on_the_day(&care.sole), on_the_day(&care.deep)], [1, 0]);
}
