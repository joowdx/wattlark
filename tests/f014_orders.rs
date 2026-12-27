//! 014 US1: the sale of a wash or a dry makes one numbered order, and names no machine.

use crate::f010_common;

use app::models::{AuditEntry, Machine, Order, PhoneRecord, SaleName, Shift};
use app::services::order_replay::Stage;
use app::services::{order_states, queue_ledger};
use f010_common::f003::ledger::audit_catalogue;
use f010_common::f003::{self, line_error, open_shift, sale_form, submit_key};
use f010_common::*;
use laravel::model::update;
use laravel::str::Uuid;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// A sale of `lines` in cash, as the app sends it.
fn sale(lines: &[(Uuid, i64, i64)]) -> Value {
    let lines = lines.iter().map(|(item, quantity, shown)| {
        json!({ "item_id": item, "quantity": quantity, "shown_minor": shown })
    });
    json!({ "payment": "cash", "lines": lines.collect::<Vec<_>>() })
}

/// The kit with an open shift of ana, signed in.
async fn opened(app: &Application) -> (Kit, String) {
    let kit = kit().await;
    audit_catalogue(&kit.pos.owner, &kit.pos.shop).await;
    open_shift(app, &kit.pos.ana, &kit.pos).await;
    (kit, sign_in(app, "ana").await)
}

fn wash_and_dry(kit: &Kit, quantity: i64) -> Value {
    sale(&[
        (kit.pos.wash.id, quantity, 6_000),
        (kit.pos.dry.id, quantity, 5_000),
    ])
}

/// The one order of the shop, with what is to do.
async fn only_order() -> order_states::OrderState {
    let mut states = order_states::of(Order::query().get().await.unwrap())
        .await
        .unwrap();
    assert_eq!(states.len(), 1);
    states.remove(0)
}

async fn name_of(sale: Uuid) -> Option<String> {
    SaleName::find(sale).await.unwrap().map(|n| n.name)
}

/// Sends a sale of `data` with `name` beside it, as the app does.
async fn named(app: &Application, token: &str, mut data: Value, name: Value) -> TestResponse {
    data["name"] = name;
    record(app, token, "sale", data).await
}

async fn numbers(app: &Application, token: &str) {
    api_post(app, "/order-numbers", token, json!({}))
        .header("x-wattlark-phone", PHONE_TOKEN)
        .await
        .assert_ok();
}

async fn assert_history_agrees() {
    assert_eq!(queue_ledger::check().await.unwrap(), None);
}

#[laravel::test]
async fn f014_as1_1_a_wash_and_a_dry_are_one_order_to_wash_with_no_machine(app: Application) {
    let (kit, token) = opened(&app).await;
    stored(&app, &token, "sale", wash_and_dry(&kit, 1)).await;

    let state = only_order().await;
    assert_eq!(state.now.stage, Stage::ToWash);
    assert_eq!(state.now.runs.len(), 2);
    assert!(state.now.runs.iter().all(|r| r.machine.is_none()));
    assert_eq!(state.order.number, 1);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_as1_1_a_sale_that_names_a_machine_is_refused(app: Application) {
    let (kit, token) = opened(&app).await;
    let mut data = wash_and_dry(&kit, 1);
    data["lines"][0]["machine_id"] = json!(kit.pos.washer.id);
    let response = record(&app, &token, "sale", data).await;
    response.assert_status(422);
    assert_eq!(f003::count("sales").await, 0);
}

#[laravel::test]
async fn f014_as1_3_the_name_is_kept_when_one_was_typed(app: Application) {
    let (kit, token) = opened(&app).await;
    let body = named(&app, &token, wash_and_dry(&kit, 1), json!("  Mrs. Reyes ")).await;
    only(&body, "stored");
    let order = only_order().await.order;
    assert_eq!(name_of(order.sale_id).await.as_deref(), Some("Mrs. Reyes"));
    assert_history_agrees().await;

    let kept = PhoneRecord::query().first_or_fail().await.unwrap();
    assert!(!kept.payload.contains("Reyes"));
    let entries = AuditEntry::query().get().await.unwrap();
    assert!(entries.iter().all(|e| !e.data.contains("Reyes")));
}

#[laravel::test]
async fn f014_as1_3_without_a_name_the_order_has_none(app: Application) {
    let (kit, token) = opened(&app).await;
    for name in [Value::Null, json!("   ")] {
        only(
            &named(&app, &token, wash_and_dry(&kit, 1), name).await,
            "stored",
        );
    }
    assert_eq!(f003::count("orders").await, 2);
    assert_eq!(f003::count("sale_names").await, 0);
    assert_eq!(f003::count("queue_entries").await, 0);
}

#[laravel::test]
async fn f014_as1_3_a_name_of_41_characters_is_refused_and_not_repeated(app: Application) {
    let (kit, token) = opened(&app).await;
    let long = "ñ".repeat(41);
    let response = named(&app, &token, wash_and_dry(&kit, 1), json!(long)).await;
    response.assert_status(422);
    assert!(!response.text().contains(&long));
    assert_eq!(f003::count("sales").await, 0);
    let fits = json!("ñ".repeat(40));
    only(
        &named(&app, &token, wash_and_dry(&kit, 1), fits).await,
        "stored",
    );
}

#[laravel::test]
async fn f014_as1_4_two_washes_and_two_dries_are_one_order_of_four(app: Application) {
    let (kit, token) = opened(&app).await;
    stored(&app, &token, "sale", wash_and_dry(&kit, 2)).await;
    assert_eq!(only_order().await.now.runs.len(), 4);
}

#[laravel::test]
async fn f014_as1_5_products_and_services_make_no_order(app: Application) {
    let (kit, token) = opened(&app).await;
    let plain = sale(&[(kit.product.id, 1, 1_500), (kit.service.id, 1, 25_000)]);
    stored(&app, &token, "sale", plain.clone()).await;
    assert_eq!(f003::count("orders").await, 0);

    let mut numbered = plain.clone();
    numbered["order_number"] = json!(1);
    refused(&app, &token, "sale", numbered, "invalid").await;
    // Its name is kept (021 research R12), and it still makes no order.
    let response = named(&app, &token, plain, json!("Mrs. Reyes")).await;
    only(&response, "stored");
    assert_eq!(f003::count("sales").await, 2);
    assert_eq!(f003::count("orders").await, 0);
}

#[laravel::test]
async fn f014_as1_6_a_sale_sent_twice_is_one_sale_and_one_order(app: Application) {
    let (kit, token) = opened(&app).await;
    let mut data = wash_and_dry(&kit, 1);
    data["submit_key"] = json!("the-same-key-twice");
    data["order_number"] = json!(1);
    numbers(&app, &token).await;
    let first = stored(&app, &token, "sale", data.clone()).await;
    let second = stored(&app, &token, "sale", data).await;
    assert_eq!(first["id"], second["id"]);
    assert_eq!(f003::count("sales").await, 1);
    assert_eq!(f003::count("orders").await, 1);
}

#[laravel::test]
async fn f014_as1_7_the_owners_counter_makes_an_order_in_the_same_queue(app: Application) {
    let (kit, token) = opened(&app).await;
    stored(&app, &token, "sale", wash_and_dry(&kit, 1)).await;

    let p = &kit.pos;
    let key = submit_key(&app, &p.owner, p).await;
    let mut form = sale_form(&key, None, &[p.line(&p.wash, 1).await]);
    form.push(("name".to_owned(), " Mrs. Reyes ".to_owned()));
    let shift = Shift::open_in(p.shop.id).await.unwrap().unwrap();
    let page = f003::record_page(&app, &p.owner, p, &shift, form).await;

    let queue = order_states::in_queue(p.shop.id).await.unwrap();
    let numbers: Vec<i64> = queue.iter().map(|o| o.order.number).collect();
    assert_eq!(numbers, [1, 201], "the tablet has 1 to 200");
    let order = &queue[1].order;
    assert_eq!(name_of(order.sale_id).await.as_deref(), Some("Mrs. Reyes"));
    page.flash(
        "order",
        json!({ "id": order.id, "number": 201, "name": "Mrs. Reyes" }),
    )
    .equals("order_names", json!(["Mrs. Reyes"]));
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_as1_7_the_counter_refuses_a_name_that_is_too_long(app: Application) {
    let (kit, _) = opened(&app).await;
    let p = &kit.pos;
    let key = submit_key(&app, &p.owner, p).await;
    let mut form = sale_form(&key, None, &[p.line(&p.wash, 1).await]);
    form.push(("name".to_owned(), "n".repeat(41)));
    let shift = Shift::open_in(p.shop.id).await.unwrap().unwrap();
    let page = f003::record_page(&app, &p.owner, p, &shift, form).await;
    assert!(line_error(&page, "name").is_some());
    assert_eq!(f003::count("sales").await, 0);
}

#[laravel::test]
async fn f014_as8_1_a_tablet_sells_a_wash_to_be_paid_later(app: Application) {
    let (kit, token) = opened(&app).await;
    let mut data = wash_and_dry(&kit, 1);
    data["payment"] = json!("later");
    stored(&app, &token, "sale", data).await;
    assert_eq!(only_order().await.owed_minor, Some(11_000));
}

#[laravel::test]
async fn f014_fr002_a_wash_is_not_sold_without_an_active_washer(app: Application) {
    let (kit, token) = opened(&app).await;
    let mut washer = Machine::find_or_fail(kit.pos.washer.id).await.unwrap();
    update!(washer { active: false }).await.unwrap();
    let response = record(&app, &token, "sale", wash_and_dry(&kit, 1)).await;
    only(&response, "refused");
    assert_eq!(f003::count("orders").await, 0);
    let dry = sale(&[(kit.pos.dry.id, 1, 5_000)]);
    stored(&app, &token, "sale", dry).await;
    assert_eq!(only_order().await.now.stage, Stage::ToDry);
}
