//! 015 US4: what each method took, over a shift, a day without a shift and a period, and the sales
//! behind each figure.

use crate::f013_common;

use std::sync::Arc;

use app::actions::{payment_methods, void_decisions};
use app::models::{Outcome, PaymentMethod, PaymentMethodVersion, Sale, VoidRequest};
use app::services::Clock;
use app::support::fake::ManualClock;
use app::support::now_ms;
use f013_common::f010::Kit;
use f013_common::f010::f003::{Pos, paid_form, submit_key, taken_by};
use f013_common::{
    MINUTE, Signed, by_method, counted, hour, opening, outcomes, sachets, shift_of, void_of,
};
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

async fn page(app: &Application, kit: &Kit, path: &str) -> AssertablePage {
    let page = app.get(path).acting_as(&kit.pos.owner).await;
    page.assert_ok();
    page.assert_inertia()
}

/// The page Payments with those by `method` that `within` selects.
async fn sales_of(
    app: &Application,
    kit: &Kit,
    method: &PaymentMethodVersion,
    within: &str,
) -> AssertablePage {
    let path = format!("/payments/taken?method={}&{within}", method.method_id);
    page(app, kit, &kit.pos.path(&path)).await
}

/// Of the payments that count.
fn references(page: &AssertablePage) -> Vec<String> {
    let payments = page
        .prop("payments.data")
        .unwrap()
        .as_array()
        .unwrap()
        .iter();
    payments
        .filter(|p| p["state"] == "counted")
        .map(|s| s["reference"].as_str().unwrap().to_owned())
        .collect()
}

fn total(page: &AssertablePage) -> i64 {
    let methods = page.prop("totals.methods").unwrap().as_array().unwrap();
    assert!(methods.len() <= 1);
    let total = |m: &Value| m["total"]["minor"].as_i64().unwrap();
    methods.iter().map(total).sum()
}

/// The total is the figure that led here, and what the listed payments add up to.
fn adds_up_to(page: &AssertablePage, figure: i64) {
    let payments = page
        .prop("payments.data")
        .unwrap()
        .as_array()
        .unwrap()
        .iter();
    let counted = payments.filter(|p| p["state"] == "counted");
    let sum: i64 = counted
        .map(|p| p["amount"]["minor"].as_i64().unwrap())
        .sum();
    assert_eq!((total(page), sum), (figure, figure));
}

/// Two sachets, 3,000, by `method`.
fn paid(kit: &Kit, shift: i64, method: &PaymentMethodVersion, number: &str) -> Value {
    let mut sale = sachets(kit, shift);
    by_method(&mut sale, method, number);
    sale
}

async fn all_stored(app: &Application, records: &[Value]) {
    assert_eq!(outcomes(app, records).await, vec!["stored"; records.len()]);
}

async fn approve_all(kit: &Kit) {
    for request in VoidRequest::query().get().await.unwrap() {
        void_decisions::decide(&kit.pos.owner, &request, Outcome::Approve, None, now_ms())
            .await
            .unwrap();
    }
}

/// The owner sells one Detergent, 1,500, on the web with no shift open.
async fn owner_sells(app: &Application, p: &Pos, method: &PaymentMethodVersion, number: &str) {
    let key = submit_key(app, &p.owner, p).await;
    let line = p.line(&p.detergent, 1).await;
    let mut form = paid_form(&key, Some(method.id), Some(number), &[line]);
    form.push(("shift_id".to_owned(), String::new()));
    app.post(p.path("/sales"))
        .acting_as(&p.owner)
        .from(&p.counter())
        .form(form)
        .await
        .assert_redirect();
    let stored = Sale::query().filter(Sale::payment_ref.eq(number));
    assert_eq!(stored.count().await.unwrap(), 1);
}

/// Ana's shift of record 1: 3,000 in cash, 6,000 by `GCash`, 3,000 by BPI and a voided BPI sale.
struct Day {
    kit: Kit,
    ana: Signed,
    bpi: PaymentMethodVersion,
    from: i64,
}

async fn day(app: &Application) -> Day {
    let (kit, ana, from) = hour(app).await;
    let bpi = kit.pos.method("BPI").await;
    kit.pos.method("Maya").await;
    let gcash = &kit.pos.gcash;
    let at = |minute: i64| from + minute * MINUTE;
    all_stored(
        app,
        &[
            ana.record(1, "shift_open", at(0), opening()),
            ana.record(2, "sale", at(1), sachets(&kit, 1)),
            ana.record(3, "sale", at(2), paid(&kit, 1, gcash, "GCASH01")),
            ana.record(4, "sale", at(3), paid(&kit, 1, &bpi, "BPI0001")),
            ana.record(5, "sale", at(4), paid(&kit, 1, gcash, "GCASH02")),
            ana.record(6, "sale", at(5), paid(&kit, 1, &bpi, "BPI0002")),
            ana.record(7, "void_request", at(6), void_of(6)),
        ],
    )
    .await;
    approve_all(&kit).await;
    Day {
        kit,
        ana,
        bpi,
        from,
    }
}

#[laravel::test]
async fn f015_as4_1_only_cash_is_expected_and_each_method_has_its_total(app: Application) {
    let Day { kit, ana, from, .. } = day(&app).await;
    let close = ana.record(8, "shift_close", from + 7 * MINUTE, counted(1, 53_000));
    all_stored(&app, &[close]).await;
    let shift = shift_of(1).await;
    page(&app, &kit, &format!("/shifts/{}", shift.id))
        .await
        .equals("shift.cash.minor", 3_000)
        .equals("shift.expected.minor", 53_000)
        .equals("shift.difference.minor", 0)
        .satisfies("shift.methods_at_closing", |m: Value| {
            taken_by(&m, "GCash") == 6_000 && taken_by(&m, "BPI") == 3_000
        });
}

#[laravel::test]
async fn f015_as4_2_a_voided_sale_is_in_no_total(app: Application) {
    let Day { kit, bpi, .. } = day(&app).await;
    let shift = shift_of(1).await;
    page(&app, &kit, &format!("/shifts/{}", shift.id))
        .await
        .equals("shift.voided.minor", 3_000)
        .satisfies("shift.methods", |m: Value| taken_by(&m, "BPI") == 3_000);
    let list = sales_of(&app, &kit, &bpi, &format!("shift={}", shift.id)).await;
    assert_eq!(references(&list), ["BPI0001"]);
    adds_up_to(&list, 3_000);
}

#[laravel::test]
async fn f015_as4_3_a_period_adds_up_shifts_and_sales_without_one(app: Application) {
    let Day {
        kit,
        ana,
        bpi,
        from,
        ..
    } = day(&app).await;
    let close = ana.record(8, "shift_close", from + 7 * MINUTE, counted(1, 53_000));
    all_stored(&app, &[close]).await;
    app.travel(2.days());
    // The web's sales have the server's own clock.
    app.swap_as(Arc::new(ManualClock::new(now_ms())) as Arc<dyn Clock>);
    owner_sells(&app, &kit.pos, &bpi, "BPI0003").await;
    let now = now_ms();
    all_stored(
        &app,
        &[
            ana.record(9, "shift_open", now + 1, opening()),
            ana.record(10, "sale", now + 2, paid(&kit, 9, &bpi, "BPI0004")),
        ],
    )
    .await;

    let shifts = page(&app, &kit, &kit.pos.path("/shifts")).await;
    let methods = shifts.prop("totals.methods").unwrap();
    assert_eq!(taken_by(methods, "BPI"), 7_500);
    assert_eq!(taken_by(methods, "GCash"), 6_000);
    let list = sales_of(&app, &kit, &bpi, "of=shifts").await;
    assert_eq!(references(&list), ["BPI0004", "BPI0003", "BPI0001"]);
    adds_up_to(&list, 7_500);

    let today = shifts.prop("no_shift.0.date").unwrap().as_str().unwrap();
    let owner = kit.pos.owner.id;
    let ana = kit.pos.ana.id;
    for (filters, figure) in [
        (format!("from={today}"), 4_500),
        (format!("from={today}&attendant={ana}"), 3_000),
        (format!("attendant={ana}"), 6_000),
    ] {
        let path = kit.pos.path(&format!("/shifts?{filters}"));
        let shown = page(&app, &kit, &path).await;
        let methods = shown.prop("totals.methods").unwrap();
        assert_eq!(taken_by(methods, "BPI"), figure, "{filters}");
        adds_up_to(
            &sales_of(&app, &kit, &bpi, &format!("of=shifts&{filters}")).await,
            figure,
        );
    }
    // A day without a shift, as its own row and page have it.
    let path = kit.pos.path(&format!("/counter/{today}?owner={owner}"));
    page(&app, &kit, &path)
        .await
        .equals("owner_id", json!(owner))
        .satisfies("methods", |m: Value| taken_by(&m, "BPI") == 1_500);
    for within in [format!("day={today}"), format!("day={today}&owner={owner}")] {
        let list = sales_of(&app, &kit, &bpi, &within).await;
        assert_eq!(references(&list), ["BPI0003"]);
        adds_up_to(&list, 1_500);
    }
    let nobody = sales_of(&app, &kit, &bpi, &format!("day={today}&owner={ana}")).await;
    adds_up_to(&nobody, 0);
}

#[laravel::test]
async fn f015_as4_4_an_unused_method_is_not_listed(app: Application) {
    let Day { kit, .. } = day(&app).await;
    let shift = shift_of(1).await;
    let path = format!("/shifts/{}", shift.id);
    let shown = page(&app, &kit, &path).await;
    shown.has_count("shift.methods", 2);
    let shown = page(&app, &kit, &kit.pos.path("/shifts")).await;
    shown.has_count("totals.methods", 2);
}

#[laravel::test]
async fn f015_as4_5_a_total_opens_its_sales(app: Application) {
    let Day { kit, from, .. } = day(&app).await;
    let shift = shift_of(1).await;
    let gcash = &kit.pos.gcash;
    let list = sales_of(&app, &kit, gcash, &format!("shift={}", shift.id)).await;
    adds_up_to(&list, 6_000);
    let sale = Sale::query()
        .filter(Sale::payment_ref.eq("GCASH02"))
        .first_or_fail()
        .await
        .unwrap();
    list.component("Payments/Index")
        .equals("filters.method", json!(gcash.method_id))
        .equals("totals.methods.0.name", "GCash")
        .equals("filters.shift", json!(shift.id))
        .equals("within.attendant", "ana")
        .equals("within.at_closing", json!(null))
        .has_count("payments.data", 2)
        .first("payments.data", |s| {
            s.equals("id", json!(sale.id))
                .equals("ts_ms", from + 4 * MINUTE)
                .equals("amount.minor", 3_000)
                .equals("reference", "GCASH02")
                .equals("by", "ana")
                .equals("device", "Counter phone")
                .equals("account", json!({ "number": "0917 555 0123" }))
                .etc()
        });
}

#[laravel::test]
async fn f015_the_sales_of_a_renamed_method_are_in_one_list(app: Application) {
    let Day {
        kit,
        ana,
        bpi,
        from,
        ..
    } = day(&app).await;
    let renamed = kit.pos.changed(&bpi, "BPI Savings", true).await;
    let sale = paid(&kit, 1, &renamed, "BPI0005");
    all_stored(&app, &[ana.record(8, "sale", from + 7 * MINUTE, sale)]).await;
    let shift = shift_of(1).await;
    let shown = page(&app, &kit, &kit.pos.path("/shifts")).await;
    let methods = shown.prop("totals.methods").unwrap();
    assert_eq!(taken_by(methods, "BPI Savings"), 6_000);
    assert_eq!(taken_by(methods, "BPI"), 0);
    let list = sales_of(&app, &kit, &bpi, &format!("shift={}", shift.id)).await;
    adds_up_to(&list, 6_000);
    list.equals("totals.methods.0.name", "BPI Savings");
}

/// Its sales came later, from a tablet that did not know. Its link still opens.
#[laravel::test]
async fn f015_as9_8_the_sales_of_a_deleted_method_are_in_a_list(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let card = kit.pos.method("Card").await;
    let method = PaymentMethod::find_or_fail(card.method_id).await.unwrap();
    payment_methods::delete(kit.pos.owner.id, &method, now_ms())
        .await
        .unwrap();
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, paid(&kit, 1, &card, "CARD001")),
    ];
    all_stored(&app, &sent).await;

    let within = format!("shift={}", shift_of(1).await.id);
    let list = sales_of(&app, &kit, &card, &within).await;
    assert_eq!(references(&list), ["CARD001"]);
    adds_up_to(&list, 3_000);
    list.equals("totals.methods.0.name", "Card");
    let none = sales_of(&app, &kit, &card, "of=shifts&from=2020-01-01&to=2020-01-02").await;
    assert!(references(&none).is_empty());
    none.satisfies("methods", |m: Value| {
        m.as_array().unwrap().iter().any(|m| m["name"] == "Card")
    });
}

/// The figure of a closed shift is the one stored at its closing; the list says so when it has
/// changed since.
#[laravel::test]
async fn f015_a_sale_that_arrives_after_closing_is_in_the_list(app: Application) {
    let (kit, ana, _) = hour(&app).await;
    let gcash = &kit.pos.gcash;
    let from = now_ms();
    all_stored(
        &app,
        &[
            ana.record(1, "shift_open", from, opening()),
            ana.record(2, "sale", from + 1, paid(&kit, 1, gcash, "GCASH01")),
        ],
    )
    .await;
    let shift = shift_of(1).await;
    app.travel(20.minutes());
    f013_common::owner_closes(&kit, &shift, 50_000).await;
    let late = paid(&kit, 1, gcash, "GCASH02");
    all_stored(&app, &[ana.record(3, "sale", from + 5 * MINUTE, late)]).await;

    let within = format!("shift={}", shift.id);
    let list = sales_of(&app, &kit, gcash, &within).await;
    assert_eq!(references(&list), ["GCASH02", "GCASH01"]);
    adds_up_to(&list, 6_000);
    list.equals("within.at_closing.minor", 3_000);
}

/// A sale made after its shift closed is in no closing figure, but in the period's.
#[laravel::test]
async fn f015_a_sale_made_after_closing_is_in_the_period_only(app: Application) {
    let (kit, ana, _) = hour(&app).await;
    let gcash = &kit.pos.gcash;
    let from = now_ms();
    all_stored(&app, &[ana.record(1, "shift_open", from, opening())]).await;
    let shift = shift_of(1).await;
    app.travel(5.minutes());
    f013_common::owner_closes(&kit, &shift, 50_000).await;
    app.travel(20.minutes());
    let late = paid(&kit, 1, gcash, "GCASH01");
    all_stored(&app, &[ana.record(2, "sale", now_ms(), late)]).await;

    let within = format!("shift={}", shift.id);
    adds_up_to(&sales_of(&app, &kit, gcash, &within).await, 0);
    let shown = page(&app, &kit, &kit.pos.path("/shifts")).await;
    assert_eq!(
        taken_by(shown.prop("totals.methods").unwrap(), "GCash"),
        3_000
    );
    adds_up_to(&sales_of(&app, &kit, gcash, "of=shifts").await, 3_000);
}

#[laravel::test]
async fn f015_what_selects_no_sales_is_404(app: Application) {
    let Day { kit, .. } = day(&app).await;
    let elsewhere = app::models::Shift::factory()
        .recycle(&kit.pos.other_shop)
        .create()
        .await
        .unwrap();
    let method = kit.pos.gcash.method_id;
    for (within, status) in [
        (format!("shift={}", elsewhere.id), 404),
        ("shift=nonsense".to_owned(), 404),
        ("day=yesterday".to_owned(), 404),
        ("day=2026-12-24&owner=nonsense".to_owned(), 404),
        ("of=shifts&attendant=nonsense".to_owned(), 404),
        ("from=yesterday".to_owned(), 400),
        ("from=2026-12-24&to=2026-12-23".to_owned(), 400),
    ] {
        let page = format!("/payments/taken?method={method}&{within}");
        app.get(kit.pos.path(&page))
            .acting_as(&kit.pos.owner)
            .await
            .assert_status(status);
    }
}
