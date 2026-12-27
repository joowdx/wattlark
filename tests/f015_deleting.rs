//! 015 US9: the owner deletes a payment method that no payment was received with. It leaves every
//! list, its name and account are free again, and the history keeps what it was.

use crate::f013_common;
use crate::f015_common;
use crate::f015_owner;

use app::models::{
    HeldDecision, HeldOutcome, HeldReason, Outcome, PaymentMethodVersion, PhoneRecord, User,
};
use app::services::AuditGate;
use app::support::now_ms;
use f003_common::*;
use f013_common::f010::{api_get, f003 as f003_common, kit};
use f013_common::{by_method, hour, opening, outcomes, sachets};
use f015_common::*;
use f015_owner::*;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use serde_json::json;

const REFERENCE: &str = "0012345678901";

fn url(method: &PaymentMethodVersion, rest: &str) -> String {
    format!("/methods/{}{rest}", method.method_id)
}

/// The list offers no deleting, and the server refuses it to a page that still does.
async fn assert_kept(app: &Application, p: &Pos, method: &PaymentMethodVersion) {
    let name = &method.name;
    assert_eq!(row(app, p, name).await["can_delete"], false, "{name}");
    let said = format!("{name} has been used, so it cannot be deleted. Turn it off instead.");
    delete(app, p, method)
        .await
        .equals("errors._code", "method_used")
        .equals("errors.payment_method", said);
    assert_eq!(current(p, name).await.id, method.id);
}

/// The list offers deleting, and it works.
async fn assert_deleted(app: &Application, p: &Pos, method: &PaymentMethodVersion) {
    let name = &method.name;
    assert_eq!(row(app, p, name).await["can_delete"], true, "{name}");
    let page = delete(app, p, method).await;
    page.flash("success", format!("{name} deleted."))
        .missing("errors._code");
    let left = list(app, p).await;
    assert!(left.iter().all(|m| m["id"] != json!(method.method_id)));
}

#[laravel::test]
async fn f015_as9_1_a_deleted_method_is_gone_from_every_list(app: Application) {
    let kit = kit().await;
    let p = &kit.pos;
    let token = kit.session(&p.ana).await;
    let card = p.method("Card").await;
    assert_deleted(&app, p, &card).await;

    assert_eq!(offered(&app, p).await, ["GCash"]);
    let body = api_get(&app, "/payment-methods", &token).await.json();
    let names: Vec<_> = body["methods"].as_array().unwrap().iter().collect();
    assert_eq!(names.len(), 1);
    assert_eq!(names[0]["name"], "GCash");
}

#[laravel::test]
async fn f015_as9_3_a_method_with_a_sale_offers_no_deleting(app: Application) {
    let p = pos().await;
    let card = p.method("Card").await;
    assert_eq!(row(&app, &p, "Card").await["can_delete"], true);
    sell_by(&app, &p, card.id, Some(REFERENCE)).await;
    assert_eq!(row(&app, &p, "Card").await["can_delete"], false);
    assert_eq!(row(&app, &p, "GCash").await["can_delete"], true);
}

#[laravel::test]
async fn f015_as9_4_a_voided_sale_keeps_its_method(app: Application) {
    let p = pos().await;
    let card = p.method("Card").await;
    let sale = sell_by(&app, &p, card.id, Some(REFERENCE)).await;
    void(&p, &sale, Some(Outcome::Approve)).await;
    assert_kept(&app, &p, &card).await;
}

#[laravel::test]
async fn f015_as9_5_a_sale_made_meanwhile_stops_the_deleting(app: Application) {
    let p = pos().await;
    let card = p.method("Card").await;
    assert_eq!(row(&app, &p, "Card").await["can_delete"], true);
    sell_by(&app, &p, card.id, Some(REFERENCE)).await;
    assert_kept(&app, &p, &card).await;
}

#[laravel::test]
async fn f015_as9_6_the_name_and_account_are_free_again(app: Application) {
    let p = pos().await;
    let content = example(BPI).content;
    let bank = add_code(&app, &p, "BPI", &content).await;
    add_named(&app, &p, "Card").await;
    let card = current(&p, "Card").await;
    assert_deleted(&app, &p, &bank).await;
    assert_deleted(&app, &p, &card).await;

    let again = add_code(&app, &p, "BPI", &content).await;
    assert_ne!(again.method_id, bank.method_id);
    add_named(&app, &p, "card").await.missing("errors._code");
    assert_ne!(current(&p, "card").await.method_id, card.method_id);
}

#[laravel::test]
async fn f015_as9_7_the_history_says_who_deleted_what(app: Application) {
    let p = pos().await;
    let earlier = User::factory().create().await.unwrap();
    let card = method_of(&p.shop, &earlier, "Card", |v| v).await;
    let from = now_ms();
    delete(&app, &p, &card).await.missing("errors._code");

    let ended = PaymentMethodVersion::find_or_fail(card.id).await.unwrap();
    let ended_ms = ended.superseded_ms.expect("its last version has ended");
    assert!((from..=now_ms()).contains(&ended_ms));
    let entry = last_entry(card.method_id).await;
    assert_eq!(
        (entry.entity.as_str(), entry.action.as_str()),
        ("payment_method", "delete")
    );
    assert_eq!(entry.actor_user_id, Some(p.owner.id));
    let data = entry.data_json();
    assert_eq!(data["version_id"], json!(card.id));
    assert_eq!(data["name"], "Card");
    assert_eq!(data["number"], json!(card.number));
    assert_eq!(data["superseded_ms"], ended_ms);

    let page = app.get("/system").acting_as(&p.owner).await;
    let newest = page.assert_inertia().prop("history").unwrap()[0].clone();
    assert_eq!(newest["who"], json!(p.owner.username));
    let what = newest["what"].as_str().unwrap();
    assert!(what.starts_with("Payment method #"), "{what}");
    assert!(what.contains(" deleted — "), "{what}");
    assert!(what.contains("name: Card"), "{what}");
}

/// The entry holds the code, so the account of a deleted method is still known.
#[laravel::test]
async fn f015_as9_7_the_history_keeps_the_code(app: Application) {
    let p = pos().await;
    let content = example(BPI).content;
    let bank = add_code(&app, &p, "BPI", &content).await;
    assert_deleted(&app, &p, &bank).await;
    let data = last_entry(bank.method_id).await.data_json();
    assert_eq!(data["code"]["content"], content);
}

#[laravel::test]
async fn f015_as9_9_a_method_that_is_off_is_deleted_too(app: Application) {
    let p = pos().await;
    let old = method_of(&p.shop, &p.owner, "Old bank", |v| v.off()).await;
    assert_deleted(&app, &p, &old).await;
    assert_eq!(offered(&app, &p).await, ["GCash"]);
}

#[laravel::test]
async fn f015_as1_11_an_attendant_cannot_delete(app: Application) {
    let p = pos().await;
    app.delete(url(&p.gcash, ""))
        .acting_as(&p.ana)
        .await
        .assert_status(403);
    assert_eq!(current(&p, "GCash").await.id, p.gcash.id);
}

/// What a deleted method was can still be shown to a customer who is at the Counter with it.
#[laravel::test]
async fn f015_a_deleted_method_is_404_except_the_code_of_a_version(app: Application) {
    let p = pos().await;
    let content = example(BPI).content;
    let bank = add_code(&app, &p, "BPI", &content).await;
    assert_deleted(&app, &p, &bank).await;

    let code_id = bank.code_id.unwrap().to_string();
    let gone: [TestRequest; 6] = [
        app.delete(url(&bank, "")),
        app.patch(url(&bank, "")).form([("active", "0")]),
        app.put(url(&bank, "/code")).form([("content", &content)]),
        app.get(url(&bank, "/code")),
        app.get(url(&bank, "/trial")),
        app.post(url(&bank, "/trial"))
            .form([("code_id", &*code_id), ("worked", "1")]),
    ];
    for request in gone {
        request.acting_as(&p.owner).await.assert_not_found();
    }
    let picture = app.get(url(&bank, &format!("/code?version={}", bank.id)));
    let picture = picture.acting_as(&p.owner).await;
    picture.assert_ok();
    assert_eq!(read_back(&picture.text()), content);
}

#[laravel::test]
async fn f015_nothing_is_deleted_while_the_history_check_fails(app: Application) {
    let p = pos().await;
    app.swap(AuditGate::new(false));
    delete(&app, &p, &p.gcash)
        .await
        .equals("errors._code", "audit_broken");
    assert_eq!(current(&p, "GCash").await.id, p.gcash.id);
}

#[laravel::test]
async fn f015_sc010_a_sale_with_an_older_version_keeps_its_method(app: Application) {
    let p = pos().await;
    let card = p.method("Card").await;
    sell_by(&app, &p, card.id, Some(REFERENCE)).await;
    let renamed = p.changed(&card, "Debit card", true).await;
    assert_kept(&app, &p, &renamed).await;
}

/// The page was open before the deleting, and the customer has paid.
#[laravel::test]
async fn f015_as9_8_a_counter_that_still_offers_the_method_can_finish_the_sale(app: Application) {
    let p = pos().await;
    let card = p.method("Card").await;
    assert_deleted(&app, &p, &card).await;
    sell_by(&app, &p, card.id, Some(REFERENCE)).await;
}

/// A record of a sale by `method` that is held in `shop`, as the tablet sent it.
async fn held(p: &Pos, method: &PaymentMethodVersion) -> PhoneRecord {
    let sent = json!({ "kind": "sale", "data": { "version_id": method.id } }).to_string();
    PhoneRecord::factory()
        .recycle(&p.shop)
        .recycle(&p.ana)
        .held(HeldReason::ReferenceUsed)
        .state(move |record, _| record.payload(sent.clone()))
        .create()
        .await
        .unwrap()
}

#[laravel::test]
async fn f015_sc010_a_record_that_waits_for_the_owner_keeps_its_method(app: Application) {
    let p = pos().await;
    let card = p.method("Card").await;
    held(&p, &card).await;
    assert_kept(&app, &p, &card).await;
}

#[laravel::test]
async fn f015_sc010_an_unreadable_record_that_waits_keeps_its_method(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let card = kit.pos.method("Card").await;
    let mut sale = sachets(&kit, 1);
    by_method(&mut sale, &card, REFERENCE);
    sale["lines"] = json!("two sachets");
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + 1, sale),
    ];
    assert_eq!(outcomes(&app, &sent).await, ["stored", "unreadable"]);
    assert_kept(&app, &kit.pos, &card).await;
}

#[laravel::test]
async fn f015_sc010_a_refused_record_does_not_keep_its_method(app: Application) {
    let p = pos().await;
    let card = p.method("Card").await;
    let record = held(&p, &card).await;
    HeldDecision::factory()
        .recycle(&p.shop)
        .recycle(&p.owner)
        .recycle(&record)
        .state(|decision, _| decision.outcome(HeldOutcome::Refuse))
        .create()
        .await
        .unwrap();
    assert_deleted(&app, &p, &card).await;
}

#[laravel::test]
async fn f015_sc010_a_tried_code_does_not_keep_its_method(app: Application) {
    let p = pos().await;
    let bank = add_code(&app, &p, "BPI", &example(BPI).content).await;
    answer(&app, &p, &bank, true).await.missing("errors._code");
    let tried = current(&p, "BPI").await;
    assert_deleted(&app, &p, &tried).await;
}
