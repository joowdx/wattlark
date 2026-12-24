//! 013 research R4: why a record that waited is held for the owner. A held record counts in no
//! total, and each reason is one the owner can act on.

mod f013_common;

use app::actions::{attendants, catalogue_items, phones};
use app::models::{HeldReason, PhoneRecord, Sale, Shift, StockEntry, VoidRequest};
use app::services::Secret;
use app::support::{Money, now_ms};
use f013_common::f010::{Kit, kit};
use f013_common::{Signed, key, send, sign_in};
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

const MINUTE: i64 = 60_000;

fn opening() -> Value {
    json!({ "opening_float_minor": 50_000 })
}

/// Two sachets, 3,000 in cash, in the shift of record `shift`.
fn sachets(kit: &Kit, shift: i64) -> Value {
    json!({
        "shift": { "key": key(shift) },
        "payment": "cash",
        "gcash_ref": null,
        "lines": [{ "item_id": kit.product.id, "quantity": 2, "machine_id": null,
                    "shown_minor": 1_500 }],
    })
}

fn closing(shift: i64) -> Value {
    json!({ "shift": { "key": key(shift) }, "counted_minor": 53_000 })
}

fn void_of(sale: i64) -> Value {
    json!({ "sale": { "key": key(sale) }, "reason": "Wrong item" })
}

fn stock_in(kit: &Kit) -> Value {
    json!({ "type": "stock_in", "lines": [{ "item_id": kit.product.id, "quantity": 5 }] })
}

/// Sends `records`; what became of each: `stored`, or why it is held.
async fn outcomes(app: &Application, records: &[Value]) -> Vec<String> {
    let answer = send(app, records).await;
    answer.assert_ok();
    let body = answer.json();
    let results = body["results"].as_array().unwrap().iter();
    results
        .map(|r| match r["result"].as_str().unwrap() {
            "held" => r["body"]["reason"].as_str().unwrap().to_owned(),
            other => other.to_owned(),
        })
        .collect()
}

/// Sales, their cash in every shift, the void requests, and the sachets on hand.
async fn figures(kit: &Kit) -> (u64, i64, u64, i64) {
    let shifts = Shift::query().get().await.unwrap();
    let totals = Shift::totals(&shifts).await.unwrap();
    (
        Sale::query().count().await.unwrap(),
        totals.values().map(|t| t.cash_minor).sum(),
        VoidRequest::query().count().await.unwrap(),
        StockEntry::on_hand(kit.product.id).await.unwrap(),
    )
}

async fn record(seq: i64) -> PhoneRecord {
    PhoneRecord::query()
        .filter(PhoneRecord::record_key.eq(key(seq)))
        .first_or_fail()
        .await
        .unwrap()
}

/// An hour with ana's sign-in at its start; the times are of its last 40 minutes.
async fn hour(app: &Application) -> (Kit, Signed, i64) {
    let kit = kit().await;
    let ana = sign_in(app, "ana").await;
    app.travel(60.minutes());
    (kit, ana, now_ms() - 40 * MINUTE)
}

#[laravel::test]
async fn f013_held_a_gcash_reference_on_another_live_sale(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let mut gcash = sachets(&kit, 1);
    gcash["payment"] = json!("gcash");
    gcash["gcash_ref"] = json!("1234567890123");
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, gcash.clone()),
        ana.record(3, "sale", from + 2 * MINUTE, gcash),
    ];
    assert_eq!(
        outcomes(&app, &sent).await,
        ["stored", "stored", "gcash_ref_used"]
    );
    assert_eq!(figures(&kit).await, (1, 0, 0, 22));
}

#[laravel::test]
async fn f013_held_a_price_the_item_did_not_have_yet(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let changes = catalogue_items::ItemChanges {
        price: Some(Money(2_000)),
        ..catalogue_items::ItemChanges::default()
    };
    catalogue_items::update(kit.pos.owner.id, &kit.product, changes, now_ms())
        .await
        .unwrap();
    app.travel(5.minutes());
    let mut at_2000 = sachets(&kit, 1);
    at_2000["lines"][0]["shown_minor"] = json!(2_000);
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, at_2000.clone()),
        ana.record(3, "sale", now_ms() - MINUTE, at_2000),
    ];
    assert_eq!(
        outcomes(&app, &sent).await,
        ["stored", "unknown_price", "stored"]
    );
    assert_eq!(figures(&kit).await, (1, 4_000, 0, 22));
}

#[laravel::test]
async fn f013_held_a_second_closing(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, sachets(&kit, 1)),
        ana.record(3, "shift_close", from + 2 * MINUTE, closing(1)),
        ana.record(4, "shift_close", from + 3 * MINUTE, closing(1)),
    ];
    let expected = ["stored", "stored", "stored", "shift_already_closed"];
    assert_eq!(outcomes(&app, &sent).await, expected);
    let shift = Shift::query().first_or_fail().await.unwrap();
    assert_eq!(shift.closed_ms, Some(from + 2 * MINUTE));
    assert_eq!(figures(&kit).await, (1, 3_000, 0, 22));
}

#[laravel::test]
async fn f013_held_a_second_void_request(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, sachets(&kit, 1)),
        ana.record(3, "void_request", from + 2 * MINUTE, void_of(2)),
        ana.record(4, "void_request", from + 3 * MINUTE, void_of(2)),
    ];
    let expected = ["stored", "stored", "stored", "void_live"];
    assert_eq!(outcomes(&app, &sent).await, expected);
    assert_eq!(figures(&kit).await.2, 1);
}

#[laravel::test]
async fn f013_held_with_the_shift_or_sale_it_belongs_to(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let sent = [
        ana.record(1, "shift_open", from, json!({})),
        ana.record(2, "sale", from + MINUTE, sachets(&kit, 1)),
        ana.record(3, "void_request", from + 2 * MINUTE, void_of(2)),
        ana.record(4, "shift_close", from + 3 * MINUTE, closing(1)),
        ana.record(5, "sale", from + 4 * MINUTE, sachets(&kit, 99)),
        ana.record(6, "stock", from + 5 * MINUTE, stock_in(&kit)),
    ];
    let waits = "waits_for_held";
    let expected = ["unreadable", waits, waits, waits, "cannot_store", "stored"];
    assert_eq!(outcomes(&app, &sent).await, expected);
    assert_eq!(record(1).await.waits_for_key, None);
    assert_eq!(record(2).await.waits_for_key, Some(key(1)));
    assert_eq!(record(3).await.waits_for_key, Some(key(2)));
    assert_eq!(record(4).await.waits_for_key, Some(key(1)));
    assert_eq!(record(5).await.waits_for_key, None);
    assert_eq!(figures(&kit).await, (0, 0, 0, 29));
}

#[laravel::test]
async fn f013_held_what_was_made_after_the_tablet_was_revoked(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    phones::revoke(kit.pos.owner.id, &kit.phone, from + 2 * MINUTE)
        .await
        .unwrap();
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, sachets(&kit, 1)),
        ana.record(3, "sale", from + 3 * MINUTE, sachets(&kit, 1)),
        ana.record(4, "stock", from + 4 * MINUTE, stock_in(&kit)),
    ];
    let after = "made_after_revoke";
    assert_eq!(
        outcomes(&app, &sent).await,
        ["stored", "stored", after, after]
    );
    assert_eq!(figures(&kit).await, (1, 3_000, 0, 22));
}

#[laravel::test]
async fn f013_held_what_a_disabled_attendant_made(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    let (owner, user) = (kit.pos.owner.id, &kit.pos.ana);
    let from = now_ms();
    // A reset ends the sign-in first; the disabling still counts for what was made with it.
    let secret = Secret::new("another-password".into());
    attendants::set_password(owner, user, secret).await.unwrap();
    app.travel(10.minutes());
    attendants::set_enabled(owner, user, false).await.unwrap();
    app.travel(10.minutes());
    attendants::set_enabled(owner, user, true).await.unwrap();
    app.travel(10.minutes());
    let sent = [
        ana.record(1, "shift_open", from + MINUTE, opening()),
        ana.record(2, "sale", from + 2 * MINUTE, sachets(&kit, 1)),
        ana.record(3, "sale", from + 12 * MINUTE, sachets(&kit, 1)),
        ana.record(4, "stock", from + 22 * MINUTE, stock_in(&kit)),
    ];
    let expected = ["stored", "stored", "made_after_disable", "stored"];
    assert_eq!(outcomes(&app, &sent).await, expected);
    assert_eq!(figures(&kit).await, (1, 3_000, 0, 27));
}

#[laravel::test]
async fn f013_held_an_attendant_the_shop_does_not_have(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let mut nobody = ana.record(1, "stock", from, stock_in(&kit));
    nobody["attendant"] = json!(Uuid::nil());
    nobody["sign_in_id"] = json!(Uuid::nil());
    let mut stranger = ana.record(2, "stock", from + MINUTE, stock_in(&kit));
    stranger["attendant"] = json!(kit.pos.stranger.id);
    let unknown = "unknown_sign_in";
    assert_eq!(
        outcomes(&app, &[nobody, stranger]).await,
        [unknown, unknown]
    );
    for seq in [1, 2] {
        let row = record(seq).await;
        assert_eq!(row.held_reason, Some(HeldReason::UnknownSignIn));
        assert_eq!((row.user_id, row.sign_in_id), (None, None));
    }
    assert_eq!(figures(&kit).await, (0, 0, 0, 24));
}

#[laravel::test]
async fn f013_a_sale_made_with_the_old_password_after_a_reset_is_stored(app: Application) {
    let (kit, ana, _) = hour(&app).await;
    let secret = Secret::new("another-password".into());
    attendants::set_password(kit.pos.owner.id, &kit.pos.ana, secret)
        .await
        .unwrap();
    app.travel(30.minutes());
    let from = now_ms() - 20 * MINUTE;
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, sachets(&kit, 1)),
    ];
    assert_eq!(outcomes(&app, &sent).await, ["stored", "stored"]);
    assert_eq!(figures(&kit).await, (1, 3_000, 0, 22));
}
