//! 013 US6: the owner accepts or refuses what the server held (AS6-4, contracts/owner-web.md
//! `held-records`). An accepted record is stored as if it had come in order; a refused one never
//! counts.

mod f013_common;

use app::actions::phones;
use app::models::{AuditEntry, HeldDecision, HeldOutcome, PhoneRecord, Sale, Shift, VoidRequest};
use app::services::phone_ledger;
use f013_common::f010::Kit;
use f013_common::{
    MINUTE, Signed, closing, hour, key, opening, outcomes, sachets, stock_in, void_of,
};
use laravel::str::Uuid;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

const AFTER: &str = "made_after_revoke";

async fn record(seq: i64) -> PhoneRecord {
    PhoneRecord::query()
        .filter(PhoneRecord::record_key.eq(key(seq)))
        .first_or_fail()
        .await
        .unwrap()
}

fn page(kit: &Kit) -> String {
    format!("/shops/{}/held-records", kit.pos.shop.id)
}

fn decide(app: &Application, kit: &Kit, id: Uuid, answer: &[(&str, &str)]) -> TestRequest {
    app.post(format!("/held-records/{id}/decision"))
        .acting_as(&kit.pos.owner)
        .from(&page(kit))
        .form(answer.to_vec())
        .follow_redirects()
}

fn accept(app: &Application, kit: &Kit, id: Uuid) -> TestRequest {
    decide(
        app,
        kit,
        id,
        &[("outcome", "accept"), ("reason", "Asked ana")],
    )
}

/// The cash of every shift.
async fn cash() -> i64 {
    let shifts = Shift::query().get().await.unwrap();
    let totals = Shift::totals(&shifts).await.unwrap();
    totals.values().map(|t| t.cash_minor).sum()
}

/// Sales in the counter's drawer at +1, then the tablet revoked at +2, then a sale at +3.
async fn revoked(app: &Application) -> (Kit, Signed, i64) {
    let (kit, ana, from) = hour(app).await;
    phones::revoke(kit.pos.owner.id, &kit.phone, from + 2 * MINUTE)
        .await
        .unwrap();
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, sachets(&kit, 1)),
        ana.record(3, "sale", from + 3 * MINUTE, sachets(&kit, 1)),
    ];
    assert_eq!(outcomes(app, &sent).await, ["stored", "stored", AFTER]);
    (kit, ana, from)
}

#[laravel::test]
async fn f013_as6_4_an_accepted_record_is_stored_as_it_was_made(app: Application) {
    let (kit, _, from) = revoked(&app).await;
    let held = record(3).await;
    assert_eq!(cash().await, 3_000, "only what was made before counts");
    app.travel(10.minutes());

    accept(&app, &kit, held.id)
        .await
        .assert_inertia()
        .component("HeldRecords")
        .flash("success", "Accepted. It counts from now on.");

    let sale = Sale::query()
        .filter(Sale::submit_key.eq(key(3)))
        .first_or_fail()
        .await
        .unwrap();
    assert_eq!(sale.recorded_by, kit.pos.ana.id);
    assert_eq!(
        (sale.ts_ms, sale.arrived_ms),
        (from + 3 * MINUTE, held.arrived_ms)
    );
    assert_eq!(cash().await, 6_000);
    let entries = AuditEntry::query()
        .filter(AuditEntry::actor_user_id.eq(Some(kit.pos.owner.id)))
        .filter(AuditEntry::entity_id.is_in([held.id, sale.id]))
        .get()
        .await
        .unwrap();
    let mut actions: Vec<_> = entries.iter().map(|e| e.action.as_str()).collect();
    actions.sort_unstable();
    assert_eq!(actions, ["accept", "record"], "the owner is who stored it");
    assert!(phone_ledger::check().await.unwrap().is_none());
}

#[laravel::test]
async fn f013_as6_4_a_refused_record_never_counts(app: Application) {
    let (kit, _, _) = revoked(&app).await;
    let held = record(3).await;
    let answer = [("outcome", "refuse"), ("reason", " Not ours ")];
    decide(&app, &kit, held.id, &answer)
        .await
        .assert_inertia()
        .flash("success", "Refused. It counts in no total.")
        .has_count("open", 0)
        .equals("decided.0.id", json!(held.id))
        .equals("decided.0.decision.outcome", "refuse")
        .equals("decided.0.decision.reason", "Not ours")
        .equals("decided.0.decision.by", json!(kit.pos.owner.username));
    assert_eq!(cash().await, 3_000);
    assert!(phone_ledger::check().await.unwrap().is_none());
}

#[laravel::test]
async fn f013_held_is_decided_once(app: Application) {
    let (kit, _, _) = revoked(&app).await;
    let held = record(3).await;
    accept(&app, &kit, held.id).await;
    let page = accept(&app, &kit, held.id).await.assert_inertia();
    page.equals("errors._code", "decided");
    let told = page.prop("errors._form").unwrap().to_string();
    let who = &kit.pos.owner.username;
    assert!(told.contains(&format!("{who} accepted this")), "{told}");
    assert_eq!(HeldDecision::query().count().await.unwrap(), 1);
    assert_eq!(cash().await, 6_000);
}

#[laravel::test]
async fn f013_held_needs_a_reason(app: Application) {
    let (kit, _, _) = revoked(&app).await;
    let held = record(3).await;
    for reason in ["", "   ", &"x".repeat(201)] {
        let answer = [("outcome", "accept"), ("reason", reason)];
        decide(&app, &kit, held.id, &answer)
            .await
            .assert_inertia()
            .has("errors.reason")
            .has_count("open", 1);
    }
    assert_eq!(HeldDecision::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn f013_held_what_cannot_be_stored_stays_held(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "shift_close", from + MINUTE, closing(1)),
        ana.record(3, "shift_close", from + 2 * MINUTE, closing(1)),
        ana.record(4, "sale", from + 3 * MINUTE, json!({})),
    ];
    assert_eq!(
        outcomes(&app, &sent).await,
        ["stored", "stored", "shift_already_closed", "unreadable"]
    );
    for (seq, why) in [
        (3, "This shift was already closed."),
        (
            4,
            "The server cannot read this record, so it cannot be stored.",
        ),
    ] {
        accept(&app, &kit, record(seq).await.id)
            .await
            .assert_inertia()
            .equals("errors.outcome", why)
            .has_count("open", 2);
    }
    assert_eq!(HeldDecision::query().count().await.unwrap(), 0);
    let answer = [("outcome", "refuse"), ("reason", "Counted twice")];
    decide(&app, &kit, record(3).await.id, &answer)
        .await
        .assert_inertia()
        .has_count("open", 1);
}

/// A reference already on another sale and a price the item never had: each is the owner's to allow.
#[laravel::test]
async fn f013_held_the_owner_allows_what_the_check_refused(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let mut gcash = sachets(&kit, 1);
    gcash["payment"] = json!("gcash");
    gcash["gcash_ref"] = json!("1234567890123");
    let mut cheap = sachets(&kit, 1);
    cheap["lines"][0]["shown_minor"] = json!(1_000);
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, gcash.clone()),
        ana.record(3, "sale", from + 2 * MINUTE, gcash),
        ana.record(4, "sale", from + 3 * MINUTE, cheap),
    ];
    let expected = ["stored", "stored", "gcash_ref_used", "unknown_price"];
    assert_eq!(outcomes(&app, &sent).await, expected);
    for seq in [3, 4] {
        accept(&app, &kit, record(seq).await.id).await;
    }
    assert_eq!(Sale::query().count().await.unwrap(), 3);
    assert_eq!(cash().await, 2_000);
}

/// A second reason that the owner has not seen is told first; they can then store it anyway.
#[laravel::test]
async fn f013_held_a_second_reason_is_told_first(app: Application) {
    let (kit, ana, from) = revoked(&app).await;
    let mut cheap = sachets(&kit, 1);
    cheap["lines"][0]["shown_minor"] = json!(1_000);
    let sent = [ana.record(4, "sale", from + 4 * MINUTE, cheap)];
    assert_eq!(outcomes(&app, &sent).await, [AFTER]);
    let id = record(4).await.id;
    let page = accept(&app, &kit, id).await.assert_inertia();
    page.equals("errors._code", "unknown_price")
        .has_count("open", 2);
    assert!(
        page.prop("errors.outcome")
            .unwrap()
            .to_string()
            .contains("never had the price")
    );

    let answer = [
        ("outcome", "accept"),
        ("reason", "Agreed"),
        ("anyway", "true"),
    ];
    decide(&app, &kit, id, &answer).await;
    assert_eq!(cash().await, 5_000);
}

/// All that ana made after the tablet was revoked: a shift with a sale, its void and its closing.
async fn whole_shift(app: &Application) -> Kit {
    let (kit, ana, from) = hour(app).await;
    phones::revoke(kit.pos.owner.id, &kit.phone, from - MINUTE)
        .await
        .unwrap();
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, sachets(&kit, 1)),
        ana.record(3, "void_request", from + 2 * MINUTE, void_of(2)),
        ana.record(4, "stock", from + 3 * MINUTE, stock_in(&kit)),
        ana.record(5, "shift_close", from + 4 * MINUTE, closing(1)),
    ];
    assert_eq!(outcomes(app, &sent).await, [AFTER; 5]);
    kit
}

#[laravel::test]
async fn f013_held_what_belongs_to_it_is_decided_with_it(app: Application) {
    let kit = whole_shift(&app).await;
    let page = app
        .get(page(&kit))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia();
    let waiting: Vec<Value> = (0..5)
        .map(|i| page.prop(&format!("open.{i}.waiting")).unwrap().clone())
        .collect();
    assert_eq!(
        waiting,
        [3, 1, 0, 0, 0],
        "the sale, its void and the closing"
    );
    page.equals("open.1.belongs_to.kind", "shift_open")
        .equals("open.2.belongs_to.id", json!(record(2).await.id));

    accept(&app, &kit, record(2).await.id)
        .await
        .assert_inertia()
        .equals("errors.outcome", "Decide the shift it belongs to first.")
        .has_count("open", 5);

    let all = [
        ("outcome", "accept"),
        ("reason", "Hers"),
        ("with_waiting", "true"),
    ];
    decide(&app, &kit, record(1).await.id, &all)
        .await
        .assert_inertia()
        .flash("success", "Accepted 4 records. They count from now on.")
        .has_count("open", 1);
    let shift = Shift::query().first_or_fail().await.unwrap();
    assert!(!shift.is_open());
    assert_eq!(shift.expected_minor, Some(53_000));
    assert_eq!(VoidRequest::query().count().await.unwrap(), 1);
    assert!(phone_ledger::check().await.unwrap().is_none());
}

#[laravel::test]
async fn f013_held_what_belongs_to_a_refused_shift_can_only_be_refused(app: Application) {
    let kit = whole_shift(&app).await;
    let refuse = [("outcome", "refuse"), ("reason", "Not ours")];
    decide(&app, &kit, record(1).await.id, &refuse).await;
    accept(&app, &kit, record(2).await.id)
        .await
        .assert_inertia()
        .equals("errors.outcome", "The shift it belongs to was refused.");
    let all = [
        ("outcome", "refuse"),
        ("reason", "Not ours"),
        ("with_waiting", "true"),
    ];
    decide(&app, &kit, record(2).await.id, &all)
        .await
        .assert_inertia()
        .flash("success", "Refused 2 records. They count in no total.")
        .has_count("open", 2);
    let refused = HeldDecision::query()
        .filter(HeldDecision::outcome.eq(HeldOutcome::Refuse))
        .count();
    assert_eq!(refused.await.unwrap(), 3);
    assert_eq!(Sale::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn f013_held_an_attendant_who_never_signed_in_there(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let mut bens = ana.record(1, "stock", from, stock_in(&kit));
    bens["attendant"] = json!(kit.pos.ben.id);
    let mut nobodys = ana.record(2, "stock", from + MINUTE, stock_in(&kit));
    nobodys["attendant"] = json!(Uuid::nil());
    let unknown = "unknown_sign_in";
    assert_eq!(outcomes(&app, &[bens, nobodys]).await, [unknown, unknown]);
    app.get(page(&kit))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
        .equals("open.0.attendant", "ben")
        .equals("open.1.attendant", json!(null));

    accept(&app, &kit, record(1).await.id).await;
    let on_hand = app::models::StockEntry::on_hand(kit.product.id);
    assert_eq!(on_hand.await.unwrap(), 29);
    accept(&app, &kit, record(2).await.id)
        .await
        .assert_inertia()
        .equals(
            "errors.outcome",
            "It names no attendant of this shop, so it cannot be stored.",
        );
}

#[laravel::test]
async fn f013_held_only_the_owner_decides(app: Application) {
    let (kit, _, _) = revoked(&app).await;
    let held = record(3).await;
    app.post(format!("/held-records/{}/decision", held.id))
        .acting_as(&kit.pos.ana)
        .form([("outcome", "accept"), ("reason", "Mine")])
        .await
        .assert_status(403);
    // One that was stored, and one that does not exist.
    for id in [record(2).await.id, Uuid::nil()] {
        app.post(format!("/held-records/{id}/decision"))
            .acting_as(&kit.pos.owner)
            .form([("outcome", "accept"), ("reason", "Mine")])
            .await
            .assert_status(404);
    }
    assert_eq!(HeldDecision::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn f013_held_the_card_says_what_it_holds_and_why(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let mut gcash = sachets(&kit, 1);
    gcash["payment"] = json!("gcash");
    gcash["gcash_ref"] = json!("1234567890123");
    let mut cheap = sachets(&kit, 1);
    cheap["lines"][0]["shown_minor"] = json!(1_000);
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, gcash.clone()),
        ana.record(3, "sale", from + 2 * MINUTE, gcash),
        ana.record(4, "sale", from + 3 * MINUTE, cheap),
        ana.record(5, "sale", from + 4 * MINUTE, json!({ "odd": true })),
    ];
    outcomes(&app, &sent).await;
    let shift = Shift::query().first_or_fail().await.unwrap();
    app.get(page(&kit))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
        .component("HeldRecords")
        .has_count("open", 3)
        .equals("open.0.kind", "sale")
        .equals("open.0.device", json!(kit.phone.name))
        .equals("open.0.attendant", "ana")
        .equals("open.0.made_ms", from + 2 * MINUTE)
        .equals("open.0.reason", "gcash_ref_used")
        .equals("open.0.clash.shift_id", json!(shift.id))
        .equals("open.0.content.total.minor", 3_000)
        .equals("open.0.content.gcash_ref", "1234567890123")
        .equals("open.0.content.lines.0.name", json!(kit.product.name))
        .equals("open.0.content.lines.0.quantity", 2)
        .equals("open.1.reason", "unknown_price")
        .equals("open.1.wrong_price.item", json!(kit.product.name))
        .equals("open.1.wrong_price.price.minor", 1_000)
        .equals("open.2.reason", "unreadable")
        .equals("open.2.content", json!(null))
        .satisfies("open.2.raw", |raw: String| raw.contains("odd"));
}
