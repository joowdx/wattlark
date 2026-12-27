//! 024 US8: one payment pays all that is owed for an order, with a row for each of its sales.

use crate::f024_common;

use app::models::{Payments, Sale, Shift};
use app::support::sha256_hex;
use f024_common::additions::*;
use f024_common::f018::f014::f010::f003::{count, last_entry};
use f024_common::f018::f014::f010::{refused, stored};
use f024_common::f018::f014::f013::by_gcash;
use f024_common::f018::f014::f013::counted;
use f024_common::f018::f014::{MINUTE, hour, key, opening, outcomes};
use f024_common::owed::*;
use f024_common::*;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn f024_as8_6_one_payment_pays_all_with_a_row_for_each_sale(app: Application) {
    let o = Box::pin(owed(&app)).await;
    assert_eq!(o.owes(&app).await, Some(ALL));
    let mut pays = o.pays(&o.both(), ALL);
    by_gcash(&o.kit, &mut pays, "1234567890");
    pays["submit_key"] = json!("one-payment-for-two");
    stored(&app, &o.token, "payment", pays.clone()).await;
    stored(&app, &o.token, "payment", pays).await;

    let rows = rows().await;
    let [first, rest] = rows.as_slice() else {
        panic!("{rows:?}")
    };
    assert_eq!(
        (first.sale_id, first.amount_minor),
        (o.order.sale_id, FIRST)
    );
    assert_eq!((rest.sale_id, rest.amount_minor), (o.rush.id, RUSH));
    assert_eq!((first.with_id, rest.with_id), (None, Some(first.id)));
    assert_eq!(first.payment_ref.as_deref(), Some("1234567890"));
    assert_eq!((&rest.payment_ref, &rest.photo_sha256), (&None, &None));
    assert_eq!(rest.payment_version_id, first.payment_version_id);
    assert_eq!(rest.shift_id, first.shift_id);
    let key = format!("one-payment-for-two:{}", o.rush.id);
    assert_eq!(rest.submit_key, sha256_hex(key.as_bytes()));

    let said = last_entry(rest.id).await.data_json();
    assert_eq!(said["with"], json!(first.id));
    let said = last_entry(first.id).await.data_json();
    assert_eq!(said.get("with"), None);
    assert_eq!(o.owes(&app).await, None);
    agrees().await;
}

#[laravel::test]
async fn f024_as8_6_the_owner_takes_all_that_is_owed(app: Application) {
    let o = Box::pin(owed(&app)).await;
    let page = o.posts(&app, FIRST).await;
    let other = "This is not what is owed for the order.";
    assert_eq!(says(&page, "amount_minor").as_deref(), Some(other));
    assert_eq!(count("later_payments").await, 0);

    let page = o.posts(&app, ALL).await;
    page.flash("success", "Took ₱848.00 for 1. In ana's shift.");
    assert_eq!(rows().await.len(), 2);
    assert_eq!(o.cash(&app).await, ALL);
    o.posts(&app, ALL)
        .await
        .equals("errors._code", "already_paid");
    agrees().await;
}

#[laravel::test]
async fn f024_as8_6_what_was_paid_at_once_is_not_paid_again(app: Application) {
    let o = Box::pin(owed(&app)).await;
    let mut laces = adding(&o.order, &[taken(1, &o.care.laces, 1, LACES)]);
    laces["payment"] = json!("cash");
    let at_once = stored(&app, &o.token, "sale", laces).await;
    assert_eq!(o.owes(&app).await, Some(ALL));

    let at_once = at_once["id"].as_str().unwrap().parse().unwrap();
    let [first, rush] = o.both();
    let three = o.pays(&[first, rush, at_once], ALL + LACES);
    refused(&app, &o.token, "payment", three, "already_paid").await;
    stored(&app, &o.token, "payment", o.pays(&[first, rush], ALL)).await;
    assert_eq!(o.cash(&app).await, ALL + LACES);
}

#[laravel::test]
async fn f024_as8_6_an_attendant_pays_exactly_what_is_owed(app: Application) {
    let o = Box::pin(owed(&app)).await;
    let [first, rush] = o.both();
    let wrong = [
        o.pays(&[first], FIRST),
        o.pays(&[rush], RUSH),
        o.pays(&[first, rush], FIRST),
        json!({ "order": { "id": o.order.id }, "payment": "cash", "amount_minor": FIRST }),
    ];
    for wrong in wrong {
        let body = refused(&app, &o.token, "payment", wrong, "invalid").await;
        assert_eq!(body["errors"]["amount_minor"].as_array().unwrap().len(), 1);
    }
    let other = sold_later(&app, &o.token, &[pairs(&o.care)]).await;
    let not_of_it = o.pays(&[first, other.sale_id], 2 * FIRST);
    refused(&app, &o.token, "payment", not_of_it, "not_found").await;
    assert_eq!(count("later_payments").await, 0);

    // Named twice, it is paid once.
    stored(&app, &o.token, "payment", o.pays(&[rush, first, rush], ALL)).await;
    assert_eq!(rows().await[0].sale_id, first);
    let again = o.pays(&[first, rush], ALL);
    refused(&app, &o.token, "payment", again, "already_paid").await;
}

#[laravel::test]
async fn f024_as8_6_an_undo_takes_all_of_it_back(app: Application) {
    let o = Box::pin(owed(&app)).await;
    o.posts(&app, ALL).await;
    let paid = rows().await;
    // Asked on the card of what was added.
    o.undoes(&app, &paid[1]).await;
    assert_eq!(count("payment_undo_requests").await, 1);
    assert_eq!(o.cash(&app).await, 0);
    assert_eq!(o.owes(&app).await, Some(ALL));
    let payments = Payments::of(o.both()).await.unwrap();
    assert!(payments.values().all(|p| p.counted().is_none()));

    let sales = o.pays(&o.both(), ALL);
    stored(&app, &o.token, "payment", sales).await;
    assert_eq!(o.cash(&app).await, ALL);
    agrees().await;
}

#[laravel::test]
async fn f024_as8_6_a_void_of_what_was_added_leaves_the_rest_paid(app: Application) {
    let o = Box::pin(owed(&app)).await;
    let mut pays = o.pays(&o.both(), ALL);
    by_gcash(&o.kit, &mut pays, "1234567890");
    stored(&app, &o.token, "payment", pays).await;
    o.voids(&app, &o.rush).await;
    assert_eq!(o.owes(&app).await, None);
    let shift = Shift::open_in(o.kit.pos.shop.id).await.unwrap().unwrap();
    let page = shift_page(&app, &o.kit, shift.id).await;
    page.equals("shift.methods.0.total.minor", FIRST);
    agrees().await;
}

#[laravel::test]
async fn f024_as8_6_a_reference_is_in_use_while_any_of_it_counts(app: Application) {
    let o = Box::pin(owed(&app)).await;
    let laces = adds(
        &app,
        &o.token,
        &o.order,
        &[taken(1, &o.care.laces, 1, LACES)],
    )
    .await;
    o.voids(&app, &laces).await;
    let mut pays = o.pays(&o.both(), ALL);
    by_gcash(&o.kit, &mut pays, "1234567890");
    stored(&app, &o.token, "payment", pays).await;

    let mut other = f024_common::f018::in_cash(&[pairs(&o.care)]);
    by_gcash(&o.kit, &mut other, "1234567890");
    refused(&app, &o.token, "sale", other.clone(), "reference_used").await;
    // The rows that are left still have it when the row with the reference no longer counts.
    let first = Sale::find_or_fail(o.order.sale_id).await.unwrap();
    let found = app::actions::sale_payments::live_with_reference(first.shop_id, "1234567890");
    assert_eq!(found.await.unwrap().unwrap().id, first.id);
    o.voids(&app, &o.rush).await;
    refused(&app, &o.token, "sale", other.clone(), "reference_used").await;
    let paid = rows().await;
    o.undoes(&app, &paid[0]).await;
    stored(&app, &o.token, "sale", other).await;
}

/// What a tablet without a connection made: the order of record 2 and what record 3 added to it.
#[laravel::test]
async fn f024_as8_6_a_payment_that_waited_until_its_shift_closed(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let care = care(&kit).await;
    offer(&kit, &care.deep, &[&care.sole, &care.rush]).await;
    let shift = json!({ "key": key(1) });
    let sale = json!({ "payment": "later", "lines": [pairs(&care)], "shift": shift,
                       "order_number": 1 });
    let added = json!({ "payment": "later", "order": { "key": key(2) }, "shift": shift,
                        "add_ons": [to_line(1, taken(1, &care.rush, 1, RUSH))] });
    let pays = |minor: i64| {
        json!({ "payment": "cash", "order": { "key": key(2) }, "shift": shift,
                "sales": [{ "key": key(2) }, { "key": key(3) }], "amount_minor": minor })
    };
    let made = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, sale),
        ana.record(3, "sale", from + 2 * MINUTE, added),
        ana.record(4, "payment", from + 3 * MINUTE, pays(FIRST)),
        ana.record(5, "payment", from + 4 * MINUTE, pays(ALL)),
        ana.record(6, "shift_close", from + 5 * MINUTE, counted(1, FLOAT + ALL)),
        // It is paid already, but the money was taken.
        ana.record(7, "payment", from + 5 * MINUTE, pays(ALL)),
    ];
    let sent = outcomes(&app, &made).await;
    let stored = "stored";
    let expected = [
        stored,
        stored,
        stored,
        "cannot_store",
        stored,
        stored,
        stored,
    ];
    assert_eq!(sent, expected);
    assert_eq!(count("later_payments").await, 4);

    let shift = Shift::query().first_or_fail().await.unwrap();
    assert_eq!(shift.expected_minor, Some(FLOAT + ALL));
    agrees().await;
}

#[laravel::test]
async fn f024_as8_6_a_payment_waits_for_each_sale_it_names(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let care = care(&kit).await;
    offer(&kit, &care.deep, &[&care.sole, &care.rush]).await;
    let shift = json!({ "key": key(1) });
    let sale = json!({ "payment": "later", "lines": [pairs(&care)], "shift": shift,
                       "order_number": 1 });
    // A price that never was.
    let added = json!({ "payment": "later", "order": { "key": key(2) }, "shift": shift,
                        "add_ons": [to_line(1, taken(1, &care.rush, 1, RUSH + 1))] });
    let pays = json!({ "payment": "cash", "order": { "key": key(2) }, "shift": shift,
                       "sales": [{ "key": key(2) }, { "key": key(3) }],
                       "amount_minor": ALL + 1 });
    let made = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, sale),
        ana.record(3, "sale", from + 2 * MINUTE, added),
        ana.record(4, "payment", from + 3 * MINUTE, pays),
    ];
    let sent = outcomes(&app, &made).await;
    assert_eq!(
        sent,
        ["stored", "stored", "unknown_price", "waits_for_held"]
    );
}
