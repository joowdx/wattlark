//! 015 US6 and AS5-6: the owner adds a payment method by its name and changes it later. Every
//! change ends one version and adds the next, so earlier sales keep what they were made with.

mod f003_common;

use app::models::{PaymentMethodVersion, Sale};
use app::services::{AuditGate, sales_ledger};
use f003_common::*;
use laravel::inertia::AssertablePage;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::json;

const NUMBER: &str = "0012345678901";

async fn add(app: &Application, p: &Pos, form: &[(&str, &str)]) -> AssertablePage {
    let list = p.path("/payment-methods");
    app.post(&list)
        .acting_as(&p.owner)
        .from(&list)
        .follow_redirects()
        .form(form.to_vec())
        .await
        .assert_inertia()
}

async fn change(
    app: &Application,
    p: &Pos,
    method: &PaymentMethodVersion,
    form: &[(&str, &str)],
) -> AssertablePage {
    app.patch(format!("/payment-methods/{}", method.method_id))
        .acting_as(&p.owner)
        .from(&p.path("/payment-methods"))
        .follow_redirects()
        .form(form.to_vec())
        .await
        .assert_inertia()
}

async fn current(p: &Pos, name: &str) -> PaymentMethodVersion {
    PaymentMethodVersion::query()
        .filter(PaymentMethodVersion::shop_id.eq(p.shop.id))
        .filter(PaymentMethodVersion::superseded_ms.is_null())
        .filter(PaymentMethodVersion::name.eq(name))
        .first()
        .await
        .unwrap()
        .unwrap_or_else(|| panic!("no method is called {name} now"))
}

/// The names the counter offers besides cash.
async fn offered(app: &Application, p: &Pos) -> Vec<String> {
    let page = app.get(p.counter()).acting_as(&p.owner).await;
    let page = page.assert_inertia();
    let methods = page.prop("methods").unwrap().as_array().unwrap();
    let names = methods.iter().map(|m| m["name"].as_str().unwrap());
    names.map(str::to_owned).collect()
}

async fn sell_by(app: &Application, p: &Pos, version: Uuid, reference: Option<&str>) -> Sale {
    let line = p.line(&p.detergent, 1).await;
    let key = submit_key(app, &p.owner, p).await;
    let mut form = paid_form(&key, Some(version), reference, &[line]);
    form.push(("shift_id".to_owned(), String::new()));
    app.post(p.path("/sales"))
        .acting_as(&p.owner)
        .from(&p.counter())
        .form(form)
        .follow_redirects()
        .await
        .assert_inertia()
        .missing("errors._code");
    let sale = last_sale().await;
    assert_eq!(sale.payment_version_id, Some(version));
    sale
}

#[laravel::test]
async fn f015_as6_1_a_method_added_by_its_name_is_used_for_sales(app: Application) {
    let p = pos().await;
    let page = add(&app, &p, &[("name", "  Card "), ("asks_reference", "1")]).await;
    let card = current(&p, "Card").await;
    page.flash("success", "Card added.")
        .has_count("methods", 2)
        .first("methods", |m| {
            m.equals("id", card.method_id)
                .equals("name", "Card")
                .equals("active", true)
                .equals("asks_reference", true)
                .etc()
        });
    assert_eq!(count("payment_codes").await, 0);
    assert_eq!(offered(&app, &p).await, ["Card", "GCash"]);
    let sale = sell_by(&app, &p, card.id, Some(NUMBER)).await;
    assert_eq!(sale.payment_ref.as_deref(), Some(NUMBER));
}

#[laravel::test]
async fn f015_as6_2_later_sales_ask_for_no_reference(app: Application) {
    let p = pos().await;
    let before = sell_by(&app, &p, p.gcash.id, Some(NUMBER)).await;
    change(&app, &p, &p.gcash, &[("asks_reference", "0")])
        .await
        .flash("success", "GCash saved.")
        .first("methods", |m| m.equals("asks_reference", false).etc());

    let now = current(&p, "GCash").await;
    let later = sell_by(&app, &p, now.id, None).await;
    assert_eq!(later.payment_ref, None);
    let kept = Sale::find_or_fail(before.id).await.unwrap();
    assert_eq!(kept.payment_ref.as_deref(), Some(NUMBER));
    assert_eq!(kept.payment_version_id, Some(p.gcash.id));
}

#[laravel::test]
async fn f015_as6_3_a_taken_name_is_refused(app: Application) {
    let p = pos().await;
    let bpi = p.method("BPI").await;
    p.changed(&bpi, "BPI", false).await;
    let stored = count("payment_method_versions").await;
    for (typed, taken) in [
        ("GCash", "GCash"),
        ("gcash ", "GCash"),
        ("bpi", "BPI"),
        ("cash", "Cash"),
    ] {
        let said = format!("{taken} is already in the list.");
        add(&app, &p, &[("name", typed), ("asks_reference", "1")])
            .await
            .equals("errors._code", "name_taken")
            .equals("errors.name", said);
    }
    change(&app, &p, &p.gcash, &[("name", "Bpi")])
        .await
        .equals("errors.name", "BPI is already in the list.");
    assert_eq!(count("payment_method_versions").await, stored);
}

#[laravel::test]
async fn f015_a_method_can_take_its_own_name_in_other_letters(app: Application) {
    let p = pos().await;
    change(&app, &p, &p.gcash, &[("name", "GCASH")]).await;
    assert_eq!(offered(&app, &p).await, ["GCASH"]);
}

#[laravel::test]
async fn f015_a_name_has_1_to_40_characters(app: Application) {
    let p = pos().await;
    for name in ["", "   ", &"é".repeat(41)] {
        add(&app, &p, &[("name", name), ("asks_reference", "1")])
            .await
            .has("errors.name");
        change(&app, &p, &p.gcash, &[("name", name)])
            .await
            .has("errors.name");
    }
    assert_eq!(count("payment_method_versions").await, 1);
    let longest = "é".repeat(40);
    add(&app, &p, &[("name", &longest), ("asks_reference", "1")]).await;
    current(&p, &longest).await;
}

#[laravel::test]
async fn f015_as5_6_cash_is_not_a_method_to_change(app: Application) {
    let p = pos().await;
    app.get(p.path("/payment-methods"))
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .component("PaymentMethods/Index")
        .has_count("methods", 1)
        .first("methods", |m| m.equals("name", "GCash").etc());
}

#[laravel::test]
async fn f015_methods_are_listed_by_name_with_those_turned_off_last(app: Application) {
    let p = pos().await;
    let bpi = p.method("BPI").await;
    p.method("maya").await;
    change(&app, &p, &bpi, &[("active", "0")]).await.satisfies(
        "methods",
        |methods: Vec<serde_json::Value>| {
            let shown: Vec<_> = methods.iter().map(|m| (&m["name"], &m["active"])).collect();
            let [gcash, maya, bpi] = [json!("GCash"), json!("maya"), json!("BPI")];
            shown
                == [
                    (&gcash, &json!(true)),
                    (&maya, &json!(true)),
                    (&bpi, &json!(false)),
                ]
        },
    );
    assert_eq!(offered(&app, &p).await, ["GCash", "maya"]);
    change(&app, &p, &bpi, &[("active", "1")]).await;
    assert_eq!(offered(&app, &p).await, ["BPI", "GCash", "maya"]);
}

#[laravel::test]
async fn f015_each_change_adds_a_version_and_its_history_entry(app: Application) {
    let p = pos().await;
    add(&app, &p, &[("name", "Card"), ("asks_reference", "1")]).await;
    let card = current(&p, "Card").await;
    let entry = last_entry(card.method_id).await;
    assert_eq!(
        (entry.entity.as_str(), entry.action.as_str()),
        ("payment_method", "create")
    );
    assert_eq!(entry.data_json(), sales_ledger::method_data(&card, None));

    let form = [("name", "Debit card"), ("asks_reference", "0")];
    change(&app, &p, &card, &form).await;
    let next = current(&p, "Debit card").await;
    let old = PaymentMethodVersion::find_or_fail(card.id).await.unwrap();
    assert_eq!(old.superseded_ms, Some(next.from_ms));
    assert_eq!(next.method_id, card.method_id);
    let entry = last_entry(card.method_id).await;
    assert_eq!(
        (entry.entity.as_str(), entry.action.as_str()),
        ("payment_method", "update")
    );
    let data = entry.data_json();
    assert_eq!(data["version_id"], json!(next.id));
    assert_eq!(data["changed"], json!(["name", "asks_reference"]));

    // Saving what is there already changes nothing.
    let versions = count("payment_method_versions").await;
    change(&app, &p, &card, &form).await;
    assert_eq!(count("payment_method_versions").await, versions);
}

#[laravel::test]
async fn f015_as1_11_an_attendant_is_refused(app: Application) {
    let p = pos().await;
    let list = p.path("/payment-methods");
    app.get(&list).acting_as(&p.ana).await.assert_status(403);
    app.post(&list)
        .acting_as(&p.ana)
        .form([("name", "Card"), ("asks_reference", "1")])
        .await
        .assert_status(403);
    app.patch(format!("/payment-methods/{}", p.gcash.method_id))
        .acting_as(&p.ana)
        .form([("active", "0")])
        .await
        .assert_status(403);
    assert_eq!(count("payment_method_versions").await, 1);
}

#[laravel::test]
async fn f015_a_shop_or_method_that_does_not_exist_is_404(app: Application) {
    let p = pos().await;
    let none = laravel::str::uuid7();
    app.get(format!("/shops/{none}/payment-methods"))
        .acting_as(&p.owner)
        .await
        .assert_not_found();
    app.patch(format!("/payment-methods/{none}"))
        .acting_as(&p.owner)
        .form([("active", "0")])
        .await
        .assert_not_found();
}

#[laravel::test]
async fn f015_no_method_is_written_while_the_history_check_fails(app: Application) {
    let p = pos().await;
    app.swap(AuditGate::new(false));
    add(&app, &p, &[("name", "Card"), ("asks_reference", "1")])
        .await
        .equals("errors._code", "audit_broken");
    change(&app, &p, &p.gcash, &[("active", "0")])
        .await
        .equals("errors._code", "audit_broken");
    assert_eq!(count("payment_method_versions").await, 1);
}
