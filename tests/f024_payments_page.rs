//! 024 US8 with 026: one payment for several sales of an order is one payment wherever the owner sees it.

use crate::f024_common;

use app::models::{LaterPayment, ReceiptDetail, ReceivedEntry, Shift};
use app::services::payment_rows::PaymentRows;
use f024_common::f018::f014::f010::f003::count;
use f024_common::f018::f014::f010::{api_get, stored};
use f024_common::f018::f014::f013::by_gcash;
use f024_common::owed::*;
use f024_common::*;
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const NUMBER: &str = "1234567890";

/// The order and its addition paid in one go by GCash, with a photo that says `read`.
async fn paid(app: &Application, o: &Owed, read: i64) -> LaterPayment {
    let mut pays = o.pays(&o.both(), ALL);
    by_gcash(&o.kit, &mut pays, NUMBER);
    pays["reference"]["source"] = json!("read");
    pays["photo"] = json!({ "sha256": "ab".repeat(32), "amount_minor": read,
        "receipt": { "instapay": "00204615", "day": "2026-12-26" } });
    stored(app, &o.token, "payment", pays).await;
    rows().await.remove(0)
}

async fn payments(app: &Application, o: &Owed, query: &str) -> AssertablePage {
    owner_page(app, &o.kit, &format!("/payments/taken?{query}")).await
}

fn listed(page: &AssertablePage) -> Vec<Value> {
    page.prop("payments.data")
        .unwrap()
        .as_array()
        .unwrap()
        .clone()
}

/// How many payments, and what those that count add up to by GCash.
fn gcash(page: &AssertablePage) -> (usize, i64) {
    let total = page.prop("totals.methods.0.total.minor");
    (
        listed(page).len(),
        total.and_then(|t| t.as_i64()).unwrap_or(0),
    )
}

#[laravel::test]
async fn f024_as8_6_it_is_one_payment_with_all_that_was_paid(app: Application) {
    let o = Box::pin(owed(&app)).await;
    let first = paid(&app, &o, ALL).await;
    let page = payments(&app, &o, "").await;
    let [payment] = listed(&page).try_into().unwrap();
    assert_eq!(payment["id"], json!(first.id));
    assert_eq!(payment["amount"]["minor"], ALL);
    assert_eq!(payment["receipt"]["amount"]["minor"], ALL);
    assert_eq!(
        payment["sale_url"],
        json!(format!("/orders/{}", o.order.id))
    );
    let sold = payment["sold"].as_str().unwrap();
    assert!(sold.contains("2 × Deep Cleaning"), "{sold}");
    assert!(sold.contains("1 × Sole Unyellowing"), "{sold}");
    assert!(sold.contains("1 × Rush Service"), "{sold}");
    let doubts = payment["doubts"].to_string();
    assert!(!doubts.contains("The receipt says"), "{doubts}");
    assert_eq!(gcash(&page), (1, ALL));
    page.equals("totals.count", 1).equals(
        "totals.open",
        json!({ "count": 1, "total": page_money(ALL) }),
    );

    // What was read belongs to the first row, in the table and in the history.
    let detail = ReceiptDetail::query().first_or_fail().await.unwrap();
    assert_eq!(count("receipt_details").await, 1);
    assert_eq!(detail.payment_id, Some(first.id));
    agrees().await;
}

fn page_money(minor: i64) -> Value {
    json!(app::http::resources::MoneyResource::new(
        app::support::Money(minor),
        "PHP"
    ))
}

#[laravel::test]
async fn f024_as8_6_the_receipt_is_compared_with_all_that_was_paid(app: Application) {
    let o = Box::pin(owed(&app)).await;
    // The amount of the first sale alone.
    paid(&app, &o, FIRST).await;
    let page = payments(&app, &o, "show=look").await;
    let [payment] = listed(&page).try_into().unwrap();
    let doubts = payment["doubts"].to_string();
    assert!(doubts.contains("The receipt says"), "{doubts}");
}

#[laravel::test]
async fn f024_as8_6_one_tick_is_for_all_of_it(app: Application) {
    let o = Box::pin(owed(&app)).await;
    let first = paid(&app, &o, ALL).await;
    let other = rows().await.remove(1);
    let url = format!("/payments/taken/{}/received", other.id);
    app.put(&url)
        .acting_as(&o.kit.pos.owner)
        .from(&o.kit.pos.path("/queue"))
        .json(json!({ "received": true }))
        .await
        .assert_redirect_to(o.kit.pos.path("/queue"));
    let tick = ReceivedEntry::query().first_or_fail().await.unwrap();
    assert_eq!(tick.payment_id, Some(first.id));
    let page = payments(&app, &o, "").await;
    page.equals("totals.open.count", 0);
    agrees().await;
}

#[laravel::test]
async fn f024_as8_6_totals_leave_out_only_the_voided_sale(app: Application) {
    let o = Box::pin(owed(&app)).await;
    paid(&app, &o, ALL).await;
    o.voids(&app, &o.rush).await;
    let page = payments(&app, &o, "").await;
    let [payment] = listed(&page).try_into().unwrap();
    assert_eq!(payment["state"], "counted");
    assert_eq!(payment["amount"]["minor"], ALL);
    assert_eq!(gcash(&page), (1, FIRST));
    page.equals("totals.open.total.minor", FIRST);

    let shift = Shift::open_in(o.kit.pos.shop.id).await.unwrap().unwrap();
    let of_shift = payments(&app, &o, &format!("shift={}", shift.id)).await;
    assert_eq!(gcash(&of_shift), (1, FIRST));

    let first = app::models::Sale::find_or_fail(o.order.sale_id).await;
    o.voids(&app, &first.unwrap()).await;
    let page = payments(&app, &o, "").await;
    let [payment] = listed(&page).try_into().unwrap();
    assert_eq!(payment["state"], "voided");
    assert_eq!(gcash(&page), (1, 0));
}

#[laravel::test]
async fn f024_as8_6_an_undo_takes_back_all_of_it(app: Application) {
    let o = Box::pin(owed(&app)).await;
    let first = paid(&app, &o, ALL).await;
    let rest = rows().await.remove(1);
    let all = PaymentRows::of(first.shop_id).await.unwrap();
    assert_eq!(all.left(first.id), None);
    assert_eq!(all.left(rest.id), None);
    o.undoes(&app, &rest).await;
    let page = payments(&app, &o, "").await;
    let [payment] = listed(&page).try_into().unwrap();
    assert_eq!(payment["state"], "undone");
    assert_eq!(gcash(&page), (1, 0));
}

#[laravel::test]
async fn f024_as8_6_both_sales_show_the_payment_and_a_number_finds_it_once(app: Application) {
    let o = Box::pin(owed(&app)).await;
    let first = paid(&app, &o, ALL).await;
    let found = payments(&app, &o, &format!("number={NUMBER}")).await;
    assert_eq!(listed(&found).len(), 1);

    let shift = Shift::open_in(o.kit.pos.shop.id).await.unwrap().unwrap();
    let page = shift_page(&app, &o.kit, shift.id).await;
    let sales = page.prop("sales").unwrap().as_array().unwrap().clone();
    assert_eq!(sales.len(), 2);
    for sale in &sales {
        assert_eq!(sale["owed"], false);
        assert_eq!(sale["payments"][0]["id"], json!(first.id));
        assert_eq!(sale["payments"][0]["amount"]["minor"], ALL);
    }

    // The tablet adds up by sale.
    let now = api_get(&app, "/shifts/current", &o.token).await.json();
    let sales = now["sales"].as_array().unwrap_or_else(|| panic!("{now}"));
    let taken = |s: &Value| s["taken"]["amount_minor"].as_i64().unwrap();
    assert_eq!(sales.iter().map(taken).sum::<i64>(), ALL);
    assert_ne!(sales[0]["taken"]["id"], sales[1]["taken"]["id"]);
}

#[laravel::test]
async fn f024_as8_6_another_payment_with_its_number_names_the_order(app: Application) {
    let o = Box::pin(owed(&app)).await;
    let first = paid(&app, &o, ALL).await;
    let all = PaymentRows::of(first.shop_id).await.unwrap();
    let rows: Vec<app::services::payment_rows::PaymentRow> = all.query().get().await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].twin_id, None);
    assert!(!rows[0].amount_differs());
}
