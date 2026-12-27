//! 011 AS1-1 to AS1-5 and AS1-8: the owner sells on the Counter with no shift of their own. The
//! sale goes into the attendant's open shift, or under the owner when none is open, and only where
//! the page said it would.

use crate::f011_common;

use std::sync::Arc;

use app::models::{AuditEntry, Sale, Shift};
use app::services::{AuditGate, Clock};
use app::support::fake::ManualClock;
use f011_common::f010::f003::shifts::at;
use f011_common::f010::f003::*;
use f011_common::f010::{kit, refused, sign_in};
use f011_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const CLOSED: &str = "ana's shift has closed. This sale will go under your name with no shift. \
                      Record it again to confirm.";

/// Ana's shift with a float of 500.00 and 915.00 of cash sales.
async fn anas_drawer(app: &Application, p: &Pos) -> Shift {
    let shift = open_shift(app, &p.ana, p).await;
    let lines = [p.line(&p.wash, 15).await, p.line(&p.detergent, 1).await];
    sell(app, &p.ana, p, &shift, None, &lines).await;
    shift
}

async fn shift_page(app: &Application, p: &Pos, shift: &Shift) -> laravel::inertia::AssertablePage {
    app.get(format!("/shifts/{}", shift.id))
        .acting_as(&p.owner)
        .await
        .assert_inertia()
}

#[laravel::test]
async fn f011_as1_1_with_no_open_shift_the_sale_has_no_shift(app: Application) {
    let p = pos().await;
    let key = submit_key(&app, &p.owner, &p).await;
    let form = sale_form(&key, None, &ninety_five(&p).await);
    post_sale(&app, &p, None, form)
        .await
        .flash("success", "Recorded ₱95.00. No shift open.")
        .has_count("sales", 1)
        .equals("sales.0.place", json!(null))
        .equals("sales.0.by_owner", true);

    let sale = Sale::query().first().await.unwrap().unwrap();
    assert_eq!(
        (sale.shift_id, sale.recorded_by, sale.phone_id),
        (None, p.owner.id, None)
    );
    assert_eq!(sale.total_minor, 9_500);
    assert_eq!(count("shifts").await, 0);
    let entry = AuditEntry::query()
        .filter(AuditEntry::entity_id.eq(sale.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(entry.data_json()["shift_id"], json!(null));
}

#[laravel::test]
async fn f011_as1_1_the_counter_page_sends_json_with_a_null_shift(app: Application) {
    let p = pos().await;
    app.post(p.path("/sales"))
        .acting_as(&p.owner)
        .from(&p.counter())
        .json(json!({
            "shift_id": null,
            "submit_key": "draft-0001-0001-0001",
            "payment": "cash",
            "lines": [{
                "item_id": p.detergent.id,
                "quantity": 1,
                "shown_minor": 1_500,
            }],
        }))
        .await
        .assert_redirect_to(p.counter());
    let sale = Sale::query().first().await.unwrap().unwrap();
    assert_eq!((sale.shift_id, sale.total_minor), (None, 1_500));
}

#[laravel::test]
async fn f011_as1_2_a_cash_sale_goes_into_the_attendants_drawer(app: Application) {
    let p = pos().await;
    let shift = anas_drawer(&app, &p).await;
    shift_page(&app, &p, &shift)
        .await
        .equals("shift.expected.text", "₱1,415.00")
        .equals("shift.owner_cash", json!(null));

    let key = submit_key(&app, &p.owner, &p).await;
    let form = sale_form(&key, None, &ninety_five(&p).await);
    post_sale(&app, &p, Some(shift.id), form)
        .await
        .flash("success", "Recorded ₱95.00 in ana's shift.")
        .equals(
            "sales.0.place",
            json!({ "shift_id": shift.id, "attendant": "ana" }),
        );
    shift_page(&app, &p, &shift)
        .await
        .equals("shift.expected.text", "₱1,510.00")
        .equals("shift.cash.minor", 101_000)
        .equals(
            "shift.owner_cash",
            json!({ "minor": 9_500, "text": "₱95.00" }),
        )
        .has_count("sales", 2)
        .equals("sales.0.by_owner", false)
        .equals("sales.1.by_owner", true)
        .equals("sales.1.recorded_by", "owner");
}

#[laravel::test]
async fn f011_as1_3_a_gcash_sale_leaves_the_expected_cash_alone(app: Application) {
    let p = pos().await;
    let shift = anas_drawer(&app, &p).await;
    let lines = ninety_five(&p).await;
    let sale = owner_sells(&app, &p, Some(&shift), Some("GC20261224"), &lines).await;
    assert_eq!(sale.shift_id, Some(shift.id));
    shift_page(&app, &p, &shift)
        .await
        .satisfies("shift.methods", |m: Value| taken_by(&m, "GCash") == 9_500)
        .equals("shift.expected.text", "₱1,415.00")
        .equals("shift.owner_cash", json!(null))
        .equals("sales.1.by_owner", true);
}

#[laravel::test]
async fn f011_as1_4_the_counter_says_where_the_sale_goes(app: Application) {
    let p = pos().await;
    let page = app
        .get(p.counter())
        .acting_as(&p.owner)
        .await
        .assert_inertia();
    page.component("Counter").equals("open_shift", json!(null));
    assert_eq!(page.prop("state"), None);

    let shift = open_shift(&app, &p.ana, &p).await;
    app.get(p.counter())
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .equals(
            "open_shift",
            json!({ "id": shift.id, "attendant": "ana", "opened_ms": shift.opened_ms, "others": [] }),
        );
}

#[laravel::test]
async fn f011_as1_4_products_show_what_is_on_hand(app: Application) {
    let k = kit().await;
    let page = app
        .get(k.pos.counter())
        .acting_as(&k.pos.owner)
        .await
        .assert_inertia();
    let items = page.prop("items").unwrap().as_array().unwrap().clone();
    let named = |name: &str| items.iter().find(|i| i["name"] == name).unwrap().clone();
    let product = named("Detergent sachet");
    assert_eq!(
        (&product["on_hand"], &product["unit"], &product["low"]),
        (&json!(24), &json!("sachet"), &json!(false))
    );
    assert_eq!(product["colour"], json!(k.product.colour.unwrap()));
    let wash = named("Wash");
    for field in ["on_hand", "unit", "low", "colour"] {
        assert_eq!(wash[field], json!(null), "{field}");
    }
}

#[laravel::test]
async fn f011_as1_4_the_counter_lists_the_owners_own_sales_today(app: Application) {
    let p = pos().await;
    let clock = ManualClock::new(at(&p, "2026-12-01T23:50"));
    app.swap_as(Arc::new(clock.clone()) as Arc<dyn Clock>);
    let lines = ninety_five(&p).await;
    owner_sells(&app, &p, None, None, &lines).await;

    clock.advance(20 * 60_000);
    let early = owner_sells(&app, &p, None, None, &lines).await;
    let shift = anas_drawer(&app, &p).await;
    clock.advance(60_000);
    let late = owner_sells(&app, &p, Some(&shift), None, &lines).await;
    app.get(p.counter())
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .has_count("sales", 2)
        .equals("sales.0.id", json!(late.id))
        .equals("sales.0.place.attendant", "ana")
        .equals("sales.1.id", json!(early.id))
        .equals("sales.1.place", json!(null));
}

#[laravel::test]
async fn f011_as1_5_the_shift_closed_before_the_sale(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let key = submit_key(&app, &p.owner, &p).await;
    let form = || async { sale_form(&key, None, &ninety_five(&p).await) };
    phone::close(&p.ana, &shift, 50_000).await.unwrap();

    post_sale(&app, &p, Some(shift.id), form().await)
        .await
        .equals("errors._code", "sale_place_changed")
        .equals("errors._form", CLOSED)
        .equals("open_shift", json!(null));
    assert_eq!(count("sales").await, 0);

    // Recording it again, now that the page shows no shift, stores it.
    post_sale(&app, &p, None, form().await).await;
    let sale = Sale::query().first().await.unwrap().unwrap();
    assert_eq!((sale.shift_id, sale.submit_key), (None, key.clone()));
}

#[laravel::test]
async fn f011_as1_5_a_shift_opened_before_the_sale(app: Application) {
    let p = pos().await;
    let key = submit_key(&app, &p.owner, &p).await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let form = sale_form(&key, None, &ninety_five(&p).await);
    post_sale(&app, &p, None, form)
        .await
        .equals("errors._code", "sale_place_changed")
        .equals(
            "errors._form",
            "ana has opened a shift. This sale will go into it. Record it again to confirm.",
        )
        .equals("open_shift.id", json!(shift.id));
    assert_eq!(count("sales").await, 0);
}

#[laravel::test]
async fn f011_as1_5_another_shift_took_its_place(app: Application) {
    let p = pos().await;
    let anas = open_shift(&app, &p.ana, &p).await;
    let key = submit_key(&app, &p.owner, &p).await;
    phone::close(&p.ana, &anas, 50_000).await.unwrap();
    let bens = open_shift(&app, &p.ben, &p).await;
    let form = sale_form(&key, None, &ninety_five(&p).await);
    post_sale(&app, &p, Some(anas.id), form)
        .await
        .equals("errors._code", "sale_place_changed")
        .satisfies("errors._form", |m: String| {
            m.starts_with("ben has opened a shift.")
        })
        .equals("open_shift.id", json!(bens.id));
    assert_eq!(count("sales").await, 0);
}

#[laravel::test]
async fn f011_as1_5_a_stored_sale_sent_again_is_not_refused(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let key = submit_key(&app, &p.owner, &p).await;
    let lines = ninety_five(&p).await;
    post_sale(&app, &p, Some(shift.id), sale_form(&key, None, &lines)).await;
    phone::close(&p.ana, &shift, 59_500).await.unwrap();

    // The first answer was lost, and the shift closed before the second try.
    post_sale(&app, &p, Some(shift.id), sale_form(&key, None, &lines))
        .await
        .flash("success", "Recorded ₱95.00 in ana's shift.");
    assert_eq!(count("sales").await, 1);
}

#[laravel::test]
async fn f011_as1_5_a_sale_that_names_no_place_is_refused(app: Application) {
    let p = pos().await;
    let form = sale_form("k1", None, &ninety_five(&p).await);
    app.post(p.path("/sales"))
        .acting_as(&p.owner)
        .from(&p.counter())
        .form(form)
        .follow_redirects()
        .await
        .assert_inertia()
        .has("errors.shift_id");
    assert_eq!(count("sales").await, 0);
}

#[laravel::test]
async fn f011_as1_5_only_the_viewed_shops_shift_counts(app: Application) {
    let p = pos().await;
    let elsewhere = Shift::factory()
        .recycle(&p.other_shop)
        .recycle(&p.stranger)
        .create()
        .await
        .unwrap();
    let lines = ninety_five(&p).await;
    post_sale(&app, &p, Some(elsewhere.id), sale_form("k1", None, &lines))
        .await
        .equals("errors._code", "sale_place_changed")
        .satisfies("errors._form", |m: String| !m.contains("cora"))
        .equals("open_shift", json!(null));
    assert_eq!(count("sales").await, 0);
    let sale = owner_sells(&app, &p, None, None, &lines).await;
    assert_eq!((sale.shop_id, sale.shift_id), (p.shop.id, None));
}

#[laravel::test]
async fn f011_as1_1_nothing_is_recorded_while_history_is_broken(app: Application) {
    let p = pos().await;
    app.swap(AuditGate::new(false));
    let form = sale_form("k1", None, &ninety_five(&p).await);
    post_sale(&app, &p, None, form)
        .await
        .equals("recording_stopped", true)
        .equals("errors._code", "audit_broken");
    assert_eq!(count("sales").await, 0);
}

#[laravel::test]
async fn f011_as1_8_there_is_no_shift_for_the_owner_to_open(app: Application) {
    let p = pos().await;
    app.post(p.path("/shifts"))
        .acting_as(&p.owner)
        .form([("float", "500.00")])
        .await
        .assert_status(405);
    assert_eq!(count("shifts").await, 0);
}

#[laravel::test]
async fn f011_as1_8_an_attendant_still_needs_their_own_shift(app: Application) {
    let k = kit().await;
    let p = &k.pos;
    let sale = json!({
        "submit_key": "draft-0001-0001-0001",
        "payment": "cash",
        "lines": [{ "item_id": k.service.id, "quantity": 1, "shown_minor": 25_000 }],
    });
    let ana = sign_in(&app, "ana").await;
    refused(&app, &ana, "sale", sale.clone(), "no_open_shift").await;

    open_shift(&app, &p.ben, p).await;
    refused(&app, &ana, "sale", sale, "no_open_shift").await;
    assert_eq!(count("sales").await, 0);
}

#[laravel::test]
async fn f010_as3_3_the_counter_sells_no_more_than_is_on_hand(app: Application) {
    let k = kit().await;
    let p = &k.pos;
    let form = |key: &str, quantity: i64| {
        json!({
            "shift_id": null, "submit_key": key, "payment": "cash",
            "lines": [{ "item_id": k.product.id, "quantity": quantity, "shown_minor": 1_500 }],
        })
    };
    let send = async |body: Value| {
        app.post(p.path("/sales"))
            .acting_as(&p.owner)
            .from(&p.counter())
            .json(body)
            .follow_redirects()
            .await
            .assert_inertia()
    };
    send(form("draft-0001-0001-0001", 25)).await.equals(
        "errors",
        json!({
            "_code": "out_of_stock",
            "lines.0.item_id": "Only 24 Detergent sachet left.",
        }),
    );
    assert_eq!(count("sales").await, 0);

    send(form("draft-0002-0002-0002", 24)).await;
    assert_eq!(count("sales").await, 1);
    send(form("draft-0003-0003-0003", 1)).await;
    assert_eq!(count("sales").await, 1);
}
