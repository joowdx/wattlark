//! 015 US1 and AS6-4: the owner confirms the details of a code. The server reads the content
//! again and takes everything from it, whatever else the page sends.

mod f003_common;
mod f015_common;
mod f015_owner;

use app::models::Sale;
use app::services::{AuditGate, sales_ledger};
use app::support::payment_qr::CodeKind;
use f003_common::*;
use f015_common::*;
use f015_owner::*;
use laravel::testing::prelude::*;
use serde_json::json;

const NUMBER: &str = "0012345678901";

#[laravel::test]
async fn f015_as1_3_the_method_has_the_name_the_owner_typed(app: Application) {
    let p = pos().await;
    let code = example(BPI);
    let form = [
        ("name", " BPI savings "),
        ("asks_reference", "1"),
        ("content", &*code.content),
    ];
    let page = add(&app, &p, &form).await;
    page.flash("success", "BPI savings added.");
    assert_eq!(offered(&app, &p).await, ["BPI savings", "GCash"]);
    let row = row(&app, &p, "BPI savings").await;
    assert_eq!(row["code"]["bank"]["name"], "BPI");
    assert_eq!(row["code"]["account_name"], "ROSA PEÑA MADEUP");
    assert_eq!(row["code"]["account_end"], "8765");
    assert_eq!(row["code"]["full_name"], json!(null));
}

#[laravel::test]
async fn f015_as1_9_a_personal_code_can_be_added(app: Application) {
    let p = pos().await;
    let method = add_code(&app, &p, "BPI", &example(BPI).content).await;
    assert_eq!(code_of(&method).await.kind, CodeKind::Personal);
}

/// Everything about the account is read from the content, also when the page says otherwise.
#[laravel::test]
async fn f015_as1_10_personal_or_business_is_taken_from_the_code(app: Application) {
    let p = pos().await;
    let code = example(BPI);
    let form = [
        ("name", "BPI"),
        ("asks_reference", "1"),
        ("content", &*code.content),
        ("kind", "business"),
        ("bank_id", "GXCHPHM2XXX"),
        ("account", "1"),
        ("account_name", "SOMEONE ELSE"),
    ];
    add(&app, &p, &form).await.missing("errors._code");
    add_code(&app, &p, "Maya", &example(BUSINESS).content).await;

    let stored = code_of(&current(&p, "BPI").await).await;
    assert_eq!(stored.content, code.content);
    assert_eq!(stored.kind, CodeKind::Personal);
    assert_eq!(stored.bank_id, code.bank_id);
    assert_eq!(stored.account, code.account);
    assert_eq!(stored.account_name, code.account_name);
    assert_eq!(stored.added_by, p.owner.id);
    assert_eq!(row(&app, &p, "BPI").await["code"]["kind"], "personal");
    assert_eq!(row(&app, &p, "Maya").await["code"]["kind"], "business");
    assert_eq!(row(&app, &p, "GCash").await["code"], json!(null));
}

#[laravel::test]
async fn f015_changed_content_is_refused(app: Application) {
    let p = pos().await;
    let methods = count("payment_methods").await;
    let changed = example(BPI).content.replace("ROSA", "RITA");
    let form = [
        ("name", "BPI"),
        ("asks_reference", "1"),
        ("content", &*changed),
    ];
    let said = "This code is damaged or was changed: its check digits do not match.";
    add(&app, &p, &form)
        .await
        .equals("errors._code", "damaged")
        .equals("errors.content", said);
    assert_eq!(count("payment_methods").await, methods);
    assert_eq!(count("payment_codes").await, 0);
}

/// The customer checks the account by its name, so there must be one.
#[laravel::test]
async fn f015_a_code_without_a_name_needs_the_full_name(app: Application) {
    let p = pos().await;
    let content = example(NAMELESS).content;
    let with = |full_name: &str| {
        vec![
            ("name", "UnionBank".to_owned()),
            ("asks_reference", "1".to_owned()),
            ("content", content.clone()),
            ("full_name", full_name.to_owned()),
        ]
    };
    for full_name in ["", "  ", &"é".repeat(61)] {
        let form = with(full_name);
        let form: Vec<_> = form.iter().map(|(k, v)| (*k, &**v)).collect();
        add(&app, &p, &form).await.has("errors.full_name");
    }
    assert_eq!(count("payment_codes").await, 0);
    let form = with(" Liza Madeup ");
    let form: Vec<_> = form.iter().map(|(k, v)| (*k, &**v)).collect();
    add(&app, &p, &form).await.missing("errors.full_name");
    let method = current(&p, "UnionBank").await;
    assert_eq!(method.full_name.as_deref(), Some("Liza Madeup"));
    assert_eq!(
        row(&app, &p, "UnionBank").await["code"]["full_name"],
        "Liza Madeup"
    );
}

#[laravel::test]
async fn f015_as6_4_a_method_gets_a_code_and_keeps_its_sales(app: Application) {
    let p = pos().await;
    let sale = sell_by(&app, &p, p.gcash.id, Some(NUMBER)).await;
    let content = example(PERSONAL).content;
    give_code(&app, &p, &p.gcash, &[("content", &content)])
        .await
        .missing("errors._code")
        .flash("success", "GCash has its new code.");

    let now = current(&p, "GCash").await;
    assert_eq!(now.method_id, p.gcash.method_id);
    assert_eq!(code_of(&now).await.content, content);
    let kept = Sale::find_or_fail(sale.id).await.unwrap();
    assert_eq!(kept.payment_version_id, Some(p.gcash.id));

    let url = format!("/payment-methods/{}/sales?from=2020-01-01", now.method_id);
    let page = app.get(url).acting_as(&p.owner).await.assert_inertia();
    page.has_count("sales", 1)
        .equals("sales.0.account", json!(null));

    let entry = last_entry(now.method_id).await.data_json();
    assert_eq!(entry["changed"], json!(["code_id"]));
    assert_eq!(entry["code"]["content"], json!(content));
}

#[laravel::test]
async fn f015_the_history_has_the_code_of_a_new_method(app: Application) {
    let p = pos().await;
    let method = add_code(&app, &p, "Maya", &example(BUSINESS).content).await;
    let code = code_of(&method).await;
    let entry = last_entry(method.method_id).await;
    assert_eq!(entry.action, "create");
    assert_eq!(
        entry.data_json(),
        sales_ledger::method_data(&method, Some(&code))
    );
}

#[laravel::test]
async fn f015_as1_11_an_attendant_gives_no_code(app: Application) {
    let p = pos().await;
    let content = example(PERSONAL).content;
    let code = format!("/payment-methods/{}/code", p.gcash.method_id);
    let trial = format!("/payment-methods/{}/code-trial", p.gcash.method_id);
    for request in [
        app.post(p.path("/payment-code-readings")),
        app.put(&code).form([("content", content)]),
        app.get(&code),
        app.get(&trial),
        app.post(&trial),
    ] {
        request.acting_as(&p.ana).await.assert_forbidden();
    }
    assert_eq!(count("payment_codes").await, 0);
}

#[laravel::test]
async fn f015_no_code_is_stored_while_the_history_check_fails(app: Application) {
    let p = pos().await;
    app.swap(AuditGate::new(false));
    let content = example(PERSONAL).content;
    give_code(&app, &p, &p.gcash, &[("content", &content)]).await;
    assert_eq!(count("payment_codes").await, 0);
    // Reading stores nothing, so it goes on.
    read(&app, &p, png(&content), Some(&p.gcash))
        .await
        .missing("errors._code");
}
