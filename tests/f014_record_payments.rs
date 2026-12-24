//! 014 US6, US8: the money of an unpaid order taken on a tablet, taken back, and its void
//! (contracts/attendant-api.md kinds `payment`, `payment_undo` and `void_request`).

mod f014_tablet;

use std::sync::Arc;

use app::models::{LaterPayment, PaymentUndoRequest, Shift, VoidRequest};
use app::services::clock::Clock;
use app::support::fake::ManualClock;
use app::support::now_ms;
use f014_tablet::f010::f003::voids;
use f014_tablet::f013::{
    SECOND_TOKEN, ask_from, by_gcash, only, outcomes_from, owner_closes, shift_of,
};
use f014_tablet::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Ana's shift with one unpaid wash, order 1, both made without a connection.
async fn owed(app: &Application) -> (Kit, Signed, i64) {
    let (kit, ana, from) = hour(app).await;
    let sold = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, unpaid(&kit, 1, 1)),
    ];
    assert_eq!(outcomes(app, &sold).await, ["stored", "stored"]);
    (kit, ana, from + 2 * MINUTE)
}

/// [`owed`] with ben, who has a shift of their own on the second tablet.
async fn owed_with_ben(app: &Application) -> (Kit, Signed, Signed, i64) {
    let (kit, ana, ben, from) = hour_of_two(app, "ben").await;
    let sold = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, unpaid(&kit, 1, 1)),
    ];
    assert_eq!(outcomes(app, &sold).await, ["stored", "stored"]);
    let bens = [ben.record(51, "shift_open", from + MINUTE, opening())];
    assert_eq!(outcomes_from(app, SECOND_TOKEN, &bens).await, ["stored"]);
    (kit, ana, ben, from + 2 * MINUTE)
}

/// Ben's record `seq` of 6,000 in cash for order 1.
async fn bens(ben: &Signed, seq: i64, made_ms: i64) -> [Value; 1] {
    let mut data = paid(2, 51);
    data["order"] = json!({ "id": order(1).await.order.id });
    [ben.record(seq, "payment", made_ms, data)]
}

/// The cash that `shift` should have, its float included.
async fn cash(shift: i64) -> i64 {
    let shift = shift_of(shift).await;
    let totals = Shift::totals(std::slice::from_ref(&shift)).await.unwrap();
    50_000 + totals[&shift.id].cash_minor
}

async fn payments() -> u64 {
    LaterPayment::query().count().await.unwrap() as u64
}

#[laravel::test]
async fn f014_as8_13_a_payment_without_a_connection_is_stored_once(app: Application) {
    let (_kit, ana, from) = owed(&app).await;
    let payment = [ana.record(3, "payment", from, paid(2, 1))];
    for _ in 0..2 {
        assert_eq!(outcomes(&app, &payment).await, ["stored"]);
    }
    assert_eq!(payments().await, 1);
    assert_eq!(order(1).await.owed_minor, None);
    assert_eq!(cash(1).await, 56_000);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_as8_13_the_answer_is_the_payment(app: Application) {
    let (_kit, ana, _) = owed(&app).await;
    let body = stored(&app, &ana.token, "payment", paid(2, 1)).await;
    assert_eq!(body["order"]["number"], 1);
    assert_eq!(body["amount_minor"], 6_000);
    assert_eq!(body.get("method"), None);
    assert_eq!(body.get("undo"), None);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_as8_13_paid_then_released_without_a_connection(app: Application) {
    let (_kit, ana, from) = owed(&app).await;
    let records = [
        ana.record(3, "payment", from, paid(2, 1)),
        ana.record(4, "queue", from + 1, marks(2, &[step("released")])),
    ];
    assert_eq!(outcomes(&app, &records).await, ["stored", "stored"]);
    assert!(order(1).await.release().is_some());
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_as8_13_a_waited_payment_goes_into_the_shift_it_names(app: Application) {
    let (kit, ana, from) = owed(&app).await;
    let shift = shift_of(1).await;
    owner_closes(&kit, &shift, 50_000).await;
    refused(&app, &ana.token, "payment", paid(2, 1), "no_open_shift").await;
    let payment = [ana.record(3, "payment", from, paid(2, 1))];
    assert_eq!(outcomes(&app, &payment).await, ["stored"]);
    let stored = LaterPayment::query().first_or_fail().await.unwrap();
    assert_eq!(stored.shift_id, Some(shift.id));
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_fr032_a_paid_order_is_refused_online_and_kept_twice_when_it_waited(app: Application) {
    let (_kit, ana, ben, from) = owed_with_ben(&app).await;
    let first = [ana.record(3, "payment", from, paid(2, 1))];
    assert_eq!(outcomes(&app, &first).await, ["stored"]);
    refused(&app, &ana.token, "payment", paid(2, 1), "already_paid").await;

    let second = bens(&ben, 52, from + MINUTE).await;
    assert_eq!(outcomes_from(&app, SECOND_TOKEN, &second).await, ["stored"]);
    assert_eq!(payments().await, 2);
    assert_eq!(cash(1).await, 56_000);
    assert_eq!(cash(51).await, 50_000);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_as8_12_two_payments_are_for_the_owner_to_check(app: Application) {
    let (kit, ana, ben, from) = owed_with_ben(&app).await;
    let second = bens(&ben, 52, from + MINUTE).await;
    assert_eq!(outcomes_from(&app, SECOND_TOKEN, &second).await, ["stored"]);
    let first = [ana.record(3, "payment", from, paid(2, 1))];
    assert_eq!(outcomes(&app, &first).await, ["stored"]);
    let page = owner_page(&app, &kit, "queue").await;
    page.assert_inertia()
        .has_count("to_check", 1)
        .equals("to_check.0.number", 1)
        .equals("to_check.0.what", "paid_twice")
        .equals("to_check.0.by", "ana")
        .equals("to_check.0.at_ms", from)
        .equals("to_check.0.amount.minor", 6_000);
}

#[laravel::test]
async fn f014_fr032_a_wrong_amount_or_a_sale_paid_at_once_is_not_taken(app: Application) {
    let (kit, ana, from) = owed(&app).await;
    let mut wrong = paid(2, 1);
    wrong["amount_minor"] = json!(5_900);
    let at_once = [ana.record(3, "sale", from, laundry(&kit, 1, 2, 1, 0))];
    assert_eq!(outcomes(&app, &at_once).await, ["stored"]);

    refused(&app, &ana.token, "payment", wrong.clone(), "invalid").await;
    refused(&app, &ana.token, "payment", paid(3, 1), "invalid").await;
    let waited = [
        ana.record(4, "payment", from + MINUTE, wrong),
        ana.record(5, "payment", from + MINUTE, paid(3, 1)),
    ];
    let held = "cannot_store";
    assert_eq!(outcomes(&app, &waited).await, [held, held]);
    assert_eq!(payments().await, 0);
}

#[laravel::test]
async fn f014_fr032_a_used_reference_is_refused_online_and_held_when_it_waited(app: Application) {
    let (kit, ana, from) = owed(&app).await;
    let mut sale = laundry(&kit, 1, 2, 1, 0);
    by_gcash(&kit, &mut sale, "9912345678901");
    let sold = [ana.record(3, "sale", from, sale)];
    assert_eq!(outcomes(&app, &sold).await, ["stored"]);

    let mut data = paid(2, 1);
    by_gcash(&kit, &mut data, "9912345678901");
    refused(&app, &ana.token, "payment", data.clone(), "reference_used").await;
    let waited = [ana.record(4, "payment", from + MINUTE, data)];
    assert_eq!(outcomes(&app, &waited).await, ["reference_used"]);
    let page = owner_page(&app, &kit, "held-records").await;
    page.assert_inertia()
        .equals("open.0.content.type", "payment")
        .equals("open.0.content.order.number", 1)
        .equals("open.0.content.amount.minor", 6_000)
        .equals("open.0.content.reference", "9912345678901")
        .equals("open.0.clash.total.minor", 6_000);
}

#[laravel::test]
async fn f014_as8_7_a_payment_of_a_voided_order_counts_only_when_it_was_made_before(
    app: Application,
) {
    let (kit, ana, ben, from) = owed_with_ben(&app).await;
    app.swap_as(Arc::new(ManualClock::new(now_ms())) as Arc<dyn Clock>);
    let sale = order(1).await.sale;
    let ask_void = json!({ "sale": { "key": key(2) }, "reason": "She went home" });
    stored(&app, &ana.token, "void_request", ask_void).await;
    let asked = voids::latest_request(&sale).await;
    voids::decide(&app, &kit.pos, &asked, "approve", "").await;

    refused(&app, &ana.token, "payment", paid(2, 1), "voided").await;
    let before = bens(&ben, 52, from).await;
    assert_eq!(outcomes_from(&app, SECOND_TOKEN, &before).await, ["stored"]);
    let after = bens(&ben, 53, now_ms()).await;
    let late = outcomes_from(&app, SECOND_TOKEN, &after).await;
    assert_eq!(late, ["cannot_store"]);
    assert_eq!(cash(51).await, 50_000);
    assert_history_agrees().await;
}

fn undo(payment: i64) -> Value {
    json!({ "payment": { "key": key(payment) }, "reason": "Wrong order" })
}

#[laravel::test]
async fn f014_fr035_an_attendant_asks_to_undo_a_payment_of_their_open_shift(app: Application) {
    let (kit, ana, from) = owed(&app).await;
    let records = [
        ana.record(3, "payment", from, paid(2, 1)),
        ana.record(4, "payment_undo", from + MINUTE, undo(3)),
    ];
    assert_eq!(outcomes(&app, &records).await, ["stored", "stored"]);
    // It counts until the owner decides.
    assert_eq!(cash(1).await, 56_000);

    refused(&app, &ana.token, "payment_undo", undo(3), "void_live").await;
    let again = [ana.record(5, "payment_undo", from + MINUTE, undo(3))];
    assert_eq!(outcomes(&app, &again).await, ["void_live"]);
    let page = owner_page(&app, &kit, "held-records").await;
    page.assert_inertia()
        .equals("open.0.content.type", "payment_undo")
        .equals("open.0.content.reason", "Wrong order")
        .equals("open.0.content.order.number", 1)
        .equals("open.0.content.amount.minor", 6_000);
    assert_eq!(PaymentUndoRequest::query().count().await.unwrap(), 1);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_fr035_the_answer_names_the_payment(app: Application) {
    let (_kit, ana, from) = owed(&app).await;
    let payment = [ana.record(3, "payment", from, paid(2, 1))];
    assert_eq!(outcomes(&app, &payment).await, ["stored"]);
    let body = stored(&app, &ana.token, "payment_undo", undo(3)).await;
    let stored = LaterPayment::query().first_or_fail().await.unwrap();
    assert_eq!(body["payment_id"], json!(stored.id));
    assert_eq!(body["reason"], "Wrong order");
}

#[laravel::test]
async fn f014_fr035_a_payment_of_someone_else_is_not_found(app: Application) {
    let (_kit, ana, ben, from) = owed_with_ben(&app).await;
    let bens = bens(&ben, 52, from).await;
    assert_eq!(outcomes_from(&app, SECOND_TOKEN, &bens).await, ["stored"]);
    let id = LaterPayment::query().first_or_fail().await.unwrap().id;
    let data = json!({ "payment": { "id": id }, "reason": "Not mine" });
    refused(&app, &ana.token, "payment_undo", data, "not_found").await;
}

#[laravel::test]
async fn f014_fr037_a_void_of_any_unpaid_order_or_of_one_paid_in_the_own_shift(app: Application) {
    let (kit, ana, ben, from) = owed_with_ben(&app).await;
    let sold = [ana.record(3, "sale", from, unpaid(&kit, 1, 2))];
    assert_eq!(outcomes(&app, &sold).await, ["stored"]);
    let void_of = async |number: i64| {
        let sale = order(number).await.sale.id;
        json!({ "sale": { "id": sale }, "reason": "She went home" })
    };
    // Ana took the money of order 1 in their own shift, so ben cannot ask for it.
    let payment = [ana.record(4, "payment", from, paid(2, 1))];
    assert_eq!(outcomes(&app, &payment).await, ["stored"]);
    let bens = async |seq: i64, data: Value| {
        let record = ben.record(seq, "void_request", now_ms(), data);
        ask_from(&app, SECOND_TOKEN, &ben.token, &record).await
    };
    let answer = bens(52, void_of(1).await).await;
    assert_eq!(only(&answer, "refused")["code"], "not_found");
    only(&bens(53, void_of(2).await).await, "stored");
    stored(&app, &ana.token, "void_request", void_of(1).await).await;
    assert_eq!(VoidRequest::query().count().await.unwrap(), 2);
    assert_history_agrees().await;
}
