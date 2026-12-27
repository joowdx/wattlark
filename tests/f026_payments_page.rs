//! 026 US1: every payment of a shop on one page, with what it was for, filters and totals.

use crate::f026_common;

use app::actions::receipt_details::NewReceipt;
use app::actions::sale_payments::{NewPayment, NewPhoto};
use app::actions::{Made, void_requests};
use app::models::{Outcome, ReceiptState};
use f026_common::f014::money::by_reference;
use f026_common::f014::{Floor, floor};
use f026_common::page::{address, data, payments, shown, sold, totals};
use f026_common::receipts::{photographed, read_from};
use f026_common::{Paid, old_shop};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

const MINUTE: i64 = 60_000;
const DAY: i64 = 24 * 60 * MINUTE;

/// The shop's day at `ms`.
fn day(f: &Floor<'_>, ms: i64) -> String {
    let at = Timestamp::from_millisecond(ms).unwrap();
    let there = at.in_tz(&f.p.shop.time_zone).unwrap();
    there.date().to_string()
}

fn ids<const N: usize>(ids: [laravel::str::Uuid; N]) -> Vec<String> {
    ids.iter().map(ToString::to_string).collect()
}

#[laravel::test]
async fn f026_as1_1_a_row_has_all_that_tells_the_payment(app: Application) {
    let f = floor(&app).await;
    let shift = f.opens(&f.p.ana).await;
    let cash = sold(&f, &f.p.ana, Some(&shift), 2, NewPayment::Cash).await;
    let number = by_reference(f.p.gcash.id, "GCASH001");
    let gcash = sold(&f, &f.p.ana, Some(&shift), 1, number).await;
    let read = photographed(&f, &shift, "GCASH002", Some(6_000)).await;

    let page = payments(&f, "").await;
    assert_eq!(shown(&page), ids([read.id, gcash.id, cash.id]));
    page.component("Payments/Index")
        .first("payments.data", |p| {
            p.equals("sale_id", json!(read.sale_id))
                .equals("later", true)
                .satisfies("sale_url", |url: String| url.starts_with("/orders/"))
                .satisfies("name", |name: String| name.ends_with(", Mrs. Reyes"))
                .equals("ts_ms", read.ts_ms)
                .equals("method.name", "GCash")
                .equals("account", json!({ "number": "0917 555 0123" }))
                .equals("amount.minor", 6_000)
                .equals("reference", "GCASH002")
                .equals("ref_source", "read")
                .equals("photo", "waiting")
                .equals("photo_url", json!(null))
                .equals("receipt.amount.minor", 6_000)
                .equals("doubts", json!([]))
                .equals("state", "counted")
                .equals("by", "ana")
                .equals("by_owner", false)
                .equals("taken_by_other", true)
                .equals("can_undo", true)
                .equals("received", json!(null))
                .etc()
        })
        .equals("payments.data.1.later", false)
        .equals("payments.data.1.reference", "GCASH001")
        .equals("payments.data.1.receipt", json!(null))
        .equals("payments.data.1.can_undo", false)
        .equals("payments.data.2.method", json!(null))
        .equals("payments.data.2.account", json!(null))
        .equals("payments.data.2.photo", "none")
        .equals("payments.data.2.amount.minor", 12_000)
        .satisfies("payments.data.2.sold", |sold: String| {
            sold.starts_with("2 × ")
        });
}

#[laravel::test]
async fn f026_as1_1_what_does_not_fit_is_said_in_words(app: Application) {
    let f = floor(&app).await;
    let shift = f.opens(&f.p.ana).await;
    let other = photographed(&f, &shift, "GCASH001", Some(6_000)).await;
    let read = photographed(&f, &shift, "GCASH002", Some(40_000)).await;
    Paid::from(&other).says("204615", None).await;
    Paid::from(&read).says("204615", None).await;

    let page = payments(&f, "").await;
    let doubts = data(&page)[0]["doubts"].clone();
    assert_eq!(doubts[0]["short"], "Receipt says ₱400.00");
    assert_eq!(
        doubts[0]["text"],
        "The receipt says ₱400.00. The payment is ₱60.00."
    );
    assert!(doubts[0].get("id").is_none());
    assert_eq!(doubts[1]["id"], json!(other.id));
    let name = data(&page)[1]["name"].clone();
    assert_eq!(doubts[1]["name"], name);
    let text = doubts[1]["text"].as_str().unwrap();
    assert!(text.contains(name.as_str().unwrap()), "{text}");
    assert_eq!(doubts.as_array().unwrap().len(), 2);
}

#[laravel::test]
async fn f026_as1_1_a_renamed_or_turned_off_method_keeps_its_payments(app: Application) {
    let f = floor(&app).await;
    let card = f.p.method("Card").await;
    let maya = f.p.method("Maya").await;
    let unused = f.p.method("Unused").await;
    for (method, number) in [
        (&f.p.gcash, "GCASH001"),
        (&card, "CARD0001"),
        (&maya, "MAYA0001"),
    ] {
        sold(&f, &f.p.owner, None, 1, by_reference(method.id, number)).await;
    }
    f.p.changed(&f.p.gcash, "GCash shop", true).await;
    f.p.changed(&maya, "Maya", false).await;
    f.p.changed(&unused, "Unused", false).await;

    let page = payments(&f, "").await;
    let named = |v: &Value| v["name"].as_str().unwrap().to_owned();
    let then: Vec<String> = data(&page).iter().map(|p| named(&p["method"])).collect();
    assert_eq!(then, ["Maya", "Card", "GCash"]);
    let total = |name: &str| (name.to_owned(), 6_000);
    assert_eq!(
        totals(&page),
        (0, ["Card", "GCash shop", "Maya"].map(total).to_vec())
    );
    let offered = page.prop("methods").unwrap().as_array().unwrap().iter();
    let offered: Vec<String> = offered.map(named).collect();
    assert_eq!(offered, ["Card", "GCash shop", "Maya"]);
    let by_card = payments(&f, &format!("method={}", card.method_id)).await;
    assert_eq!(data(&by_card).len(), 1);
}

#[laravel::test]
async fn f026_as1_2_each_payment_is_at_its_own_time(app: Application) {
    let f = floor(&app).await;
    let shift = f.opens(&f.p.ana).await;
    let early = f.sell_later(Some(&shift), 1, 0).await;
    f.sell_later(Some(&shift), 3, 0).await;
    let between = sold(&f, &f.p.ana, Some(&shift), 1, NewPayment::Cash).await;
    let paid = f.takes_cash(&f.p.ana, &shift, &early).await;
    let page = payments(&f, "").await;
    assert_eq!(shown(&page), ids([paid.id, between.id]));
    page.equals("payments.data.0.ts_ms", paid.ts_ms);
}

#[laravel::test]
async fn f026_as1_3_the_last_seven_days_or_what_the_address_says(app: Application) {
    let f = floor(&app).await;
    let sell = |payment| sold(&f, &f.p.owner, None, 1, payment);
    let first = sell(NewPayment::Cash).await;
    f.wait(DAY);
    let second = sell(by_reference(f.p.gcash.id, "GCASH001")).await;
    f.wait(6 * DAY);
    let third = sell(NewPayment::Cash).await;

    let page = payments(&f, "").await;
    assert_eq!(shown(&page), ids([third.id, second.id]));
    let none = |key: &str| page.prop(&format!("filters.{key}")).unwrap().is_null();
    for key in [
        "from", "to", "method", "show", "number", "shift", "day", "owner", "of",
    ] {
        assert!(none(key), "{key}");
    }
    let from = day(&f, first.ts_ms);
    let page = payments(&f, &format!("from={from}")).await;
    assert_eq!(shown(&page), ids([third.id, second.id, first.id]));
    page.equals("filters.from", from.as_str());
    let page = payments(&f, &format!("from={from}&to={from}")).await;
    assert_eq!(shown(&page), ids([first.id]));
    let page = payments(&f, &format!("from={from}&method=cash")).await;
    assert_eq!(shown(&page), ids([third.id, first.id]));
    let page = payments(&f, &format!("method={}", f.p.gcash.method_id)).await;
    assert_eq!(shown(&page), ids([second.id]));

    Paid::from(&second).ticked(&f.p.owner, true, f.now()).await;
    let page = payments(&f, "show=open").await;
    assert_eq!(shown(&page), Vec::<String>::new());
    let page = payments(&f, "number=cash0").await;
    assert_eq!(shown(&page), ids([second.id]));
}

#[laravel::test]
async fn f026_as1_3_what_cannot_be_is_refused(app: Application) {
    let f = floor(&app).await;
    let sale = sold(&f, &f.p.owner, None, 1, NewPayment::Cash).await;
    for (query, field) in [
        ("from=2026-02-31", "from"),
        ("to=tomorrow", "to"),
        ("from=2026-02-02&to=2026-02-01", "to"),
        ("number=ab1", "number"),
        (&format!("number={}", "1".repeat(101)), "number"),
    ] {
        let page = app.get(address(&f, query)).acting_as(&f.p.owner).await;
        page.assert_status(400);
        let page = page.assert_inertia();
        assert_eq!(data(&page).len(), 0, "{query}");
        let said = page.prop(&format!("fields.{field}"));
        assert!(said.is_some_and(|s| s.is_string()), "{query}");
    }
    let nobody = sale.id;
    for query in [
        format!("method={nobody}"),
        "method=gold".to_owned(),
        format!("shift={nobody}"),
        "day=yesterday".to_owned(),
    ] {
        let page = app.get(address(&f, &query)).acting_as(&f.p.owner).await;
        page.assert_not_found();
    }
}

#[laravel::test]
async fn f026_as1_4_the_totals_are_of_all_not_of_the_first_ones(app: Application) {
    let f = floor(&app).await;
    for n in 0..60 {
        let payment = match n % 3 {
            0 => by_reference(f.p.gcash.id, &format!("GCASH{n:03}")),
            _ => NewPayment::Cash,
        };
        sold(&f, &f.p.owner, None, 1, payment).await;
    }
    let page = payments(&f, "").await;
    assert_eq!(data(&page).len(), 50);
    assert_eq!(
        totals(&page),
        (240_000, vec![("GCash".to_owned(), 120_000)])
    );
    page.equals("totals.count", 60)
        .equals("totals.open.count", 20)
        .equals("totals.open.total.minor", 120_000)
        .equals("totals.look", 0);
    let page = payments(&f, &format!("method={}&show=look", f.p.gcash.method_id)).await;
    assert_eq!(totals(&page), (0, Vec::new()));
    page.equals("totals.count", 0)
        .equals("totals.open.count", 20);
}

#[laravel::test]
async fn f026_as1_5_what_does_not_count_is_listed_and_not_summed(app: Application) {
    let f = floor(&app).await;
    let shift = f.opens(&f.p.ana).await;
    let undone = f.sell_later(Some(&shift), 1, 0).await;
    let undone = f.takes_cash(&f.p.ana, &shift, &undone).await;
    f.undoes(&undone).await;
    let voided = sold(&f, &f.p.ana, Some(&shift), 1, NewPayment::Cash).await;
    let made = Made::at(f.now());
    let void = void_requests::request(&f.p.owner, &voided, "Wrong order", None, &made);
    void.await.unwrap();
    let kept = sold(&f, &f.p.ana, Some(&shift), 2, NewPayment::Cash).await;

    let page = payments(&f, "").await;
    assert_eq!(shown(&page), ids([kept.id, voided.id, undone.id]));
    assert_eq!(totals(&page), (12_000, Vec::new()));
    page.equals("totals.count", 3)
        .equals("totals.open.count", 0)
        .equals("payments.data.0.state", "counted")
        .equals("payments.data.1.state", "voided")
        .equals("payments.data.2.state", "undone")
        .has_count("payments.data.2.undos", 1)
        .equals("payments.data.2.can_undo", false);
}

#[laravel::test]
async fn f026_as1_6_a_figure_of_a_shift_opens_its_payments(app: Application) {
    let f = floor(&app).await;
    let shift = f.opens(&f.p.ana).await;
    let gcash = sold(
        &f,
        &f.p.ana,
        Some(&shift),
        1,
        by_reference(f.p.gcash.id, "GCASH001"),
    )
    .await;
    let cash = sold(&f, &f.p.ana, Some(&shift), 2, NewPayment::Cash).await;
    let within = format!("shift={}", shift.id);
    payments(&f, &within)
        .await
        .equals("within", json!({ "attendant": "ana", "at_closing": null }));
    f.closes(&f.p.ana, &shift, 62_000).await;
    sold(&f, &f.p.owner, None, 1, NewPayment::Cash).await;

    let by = |method: String| format!("{within}&method={method}");
    let page = payments(&f, &by(f.p.gcash.method_id.to_string())).await;
    assert_eq!(shown(&page), ids([gcash.id]));
    page.equals("within.attendant", "ana")
        .equals("within.at_closing.minor", 6_000);
    let part = format!("{}&show=open", by(f.p.gcash.method_id.to_string()));
    let page = payments(&f, &part).await;
    page.equals("within.at_closing", json!(null));
    let page = payments(&f, &by("cash".to_owned())).await;
    assert_eq!(shown(&page), ids([cash.id]));
    page.equals("within.at_closing.minor", 12_000);
    let page = payments(&f, "of=shifts&method=cash").await;
    assert_eq!(data(&page).len(), 2);
    page.equals("within", json!({ "attendant": null, "at_closing": null }));
}

#[laravel::test]
async fn f026_as1_7_a_payment_made_offline_is_at_its_own_time(app: Application) {
    let f = floor(&app).await;
    let shift = f.opens(&f.p.ana).await;
    let order = f.sell_later(Some(&shift), 1, 0).await;
    let made = f.now();
    f.wait(MINUTE);
    let after = sold(&f, &f.p.ana, Some(&shift), 1, NewPayment::Cash).await;
    f.wait(20 * MINUTE);
    let offline = f.took_offline(&f.p.ana, &shift, &order, made).await;
    let page = payments(&f, "").await;
    assert_eq!(shown(&page), ids([after.id, offline.id]));
    page.equals("payments.data.1.ts_ms", made)
        .satisfies("payments.data.1.arrived_ms", |ms: i64| {
            ms >= made + 20 * MINUTE
        })
        .equals("payments.data.1.time_certain", offline.time_certain)
        .satisfies("payments.data.1.device", |device: Value| device.is_string());
}

#[laravel::test]
async fn f026_as1_8_a_shop_without_payments_has_an_empty_list(app: Application) {
    let f = floor(&app).await;
    let page = payments(&f, "").await;
    assert_eq!(totals(&page), (0, Vec::new()));
    page.has_count("payments.data", 0)
        .equals("totals.count", 0)
        .equals("fields", json!({}));
}

#[laravel::test]
async fn f026_as1_9_only_the_owner_gets_it(app: Application) {
    let f = floor(&app).await;
    let page = app.get(address(&f, "")).acting_as(&f.p.ana).await;
    assert_ne!(page.status().as_u16(), 200);
    app.get(address(&f, "")).await.assert_redirect();
}

#[laravel::test(app = old_shop::on_its_own_file)]
async fn f026_as1_10_payments_from_before_are_listed_and_none_is_received(app: Application) {
    old_shop::upgraded(&app).await;
    let shop = old_shop::id("shop");
    let owner = app::models::User::find_or_fail(old_shop::id("owner"));
    let owner = owner.await.unwrap();
    let page = app
        .get(format!("/shops/{shop}/payments/taken?from=2026-11-01"))
        .acting_as(&owner)
        .await
        .assert_inertia();
    let rows = data(&page);
    assert_eq!(rows.len(), 12);
    assert_eq!(rows.iter().filter(|r| r["state"] == "counted").count(), 9);
    assert!(rows.iter().all(|r| r["received"].is_null()));
    page.equals("totals.count", 12)
        .equals("totals.open.count", 7)
        .equals("totals.look", 3);
}

#[laravel::test]
async fn f026_as1_5_a_request_to_undo_still_waiting_leaves_it_counted(app: Application) {
    let f = floor(&app).await;
    let shift = f.opens(&f.p.ana).await;
    let order = f.sell_later(Some(&shift), 1, 0).await;
    let paid = f.takes_cash(&f.p.ana, &shift, &order).await;
    let asked = f.asks_undo(&f.p.ana, &paid).await.unwrap();
    let page = payments(&f, "").await;
    assert_eq!(totals(&page), (6_000, Vec::new()));
    page.equals("payments.data.0.undos.0.decision", json!(null))
        .equals("payments.data.0.can_undo", false);
    f.answers(&asked, Outcome::Reject).await;
    let page = payments(&f, "").await;
    page.equals("payments.data.0.can_undo", true);
}

#[laravel::test]
async fn f026_as5_1_what_was_read_from_the_receipt_is_there_and_can_be_searched(app: Application) {
    let f = floor(&app).await;
    let shift = f.opens(&f.p.ana).await;
    let text = |s: &str| Some(s.to_owned());
    let photo = NewPhoto {
        sha256: "b".repeat(64),
        amount_minor: Some(6_000),
        receipt: Some(Box::new(NewReceipt {
            reference: text("1F70 0A3C 5521"),
            instapay: text("204615"),
            day: text("2026-01-02"),
            time: text("23:54"),
            account: text("0917 555 0199"),
            account_name: text("LI*A S."),
            state: Some(ReceiptState::Processing),
            ..NewReceipt::default()
        })),
    };
    let paid = read_from(&f, &shift, "204615", photo).await;
    let page = payments(&f, "show=look").await;
    assert_eq!(shown(&page), ids([paid.id]));
    let receipt = &data(&page)[0]["receipt"];
    assert_eq!(receipt["amount"]["minor"], 6_000);
    for (name, value) in [
        ("day", "2026-01-02"),
        ("time", "23:54"),
        ("reference", "1F70 0A3C 5521"),
        ("instapay", "204615"),
        ("account", "0917 555 0199"),
        ("account_name", "LI*A S."),
    ] {
        assert_eq!(receipt[name], value, "{name}");
    }
    let doubts = data(&page)[0]["doubts"].clone();
    let short = |d: &Value| d["short"].as_str().unwrap().to_owned();
    let doubts: Vec<String> = doubts.as_array().unwrap().iter().map(short).collect();
    assert_eq!(doubts.len(), 3, "{doubts:?}");
    assert_eq!(doubts[0], "Receipt says processing");
    assert_eq!(doubts[1], "Paid to another account");
    for number in ["1f700a3c5521", "00204615", "3c-5521"] {
        let page = payments(&f, &format!("number={number}")).await;
        assert_eq!(shown(&page), ids([paid.id]), "{number}");
    }
}

#[laravel::test]
async fn f026_as3_1_a_tick_on_the_page(app: Application) {
    let f = floor(&app).await;
    let sale = sold(
        &f,
        &f.p.owner,
        None,
        1,
        by_reference(f.p.gcash.id, "GCASH001"),
    )
    .await;
    let received = json!({ "received": true });
    let answer = app
        .put(format!("/payments/taken/{}/received", sale.id))
        .from(&address(&f, ""))
        .acting_as(&f.p.owner)
        .json(received)
        .await;
    answer.assert_redirect_to(address(&f, ""));
    payments(&f, "")
        .await
        .equals("payments.data.0.received.by", "owner")
        .equals("totals.open.count", 0);
}

#[laravel::test]
async fn f014_fr035_the_payment_of_a_voided_sale_cannot_be_undone(app: Application) {
    let f = floor(&app).await;
    let shift = f.opens(&f.p.ana).await;
    let order = f.sell_later(Some(&shift), 1, 0).await;
    f.takes_cash(&f.p.ana, &shift, &order).await;
    let sale = f.sale(&order).await;
    void_requests::request(&f.p.owner, &sale, "Wrong order", None, &Made::at(f.now()))
        .await
        .unwrap();
    payments(&f, "")
        .await
        .equals("payments.data.0.state", "voided")
        .equals("payments.data.0.can_undo", false);
}
