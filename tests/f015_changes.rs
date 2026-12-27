//! 015 US5: the owner changes a method's code, name and account. Sales keep what they were made
//! with, and the history says who changed what.

use crate::f003_common;
use crate::f015_common;
use crate::f015_owner;

use app::models::PaymentCode;
use f003_common::*;
use f015_common::*;
use f015_owner::*;
use laravel::testing::prelude::*;
use serde_json::json;

const NUMBER: &str = "0012345678901";
const OTHER: &str = "This code belongs to another account. Confirm the change.";

#[laravel::test]
async fn f015_as5_1_old_sales_keep_their_account_after_a_new_code(app: Application) {
    let p = pos().await;
    let old = add_code(&app, &p, "Bank", &example(BPI).content).await;
    sell_by(&app, &p, old.id, Some(NUMBER)).await;
    let content = example(BUSINESS).content;
    let form = [("content", &*content), ("other_account", "1")];
    give_code(&app, &p, &old, &form)
        .await
        .missing("errors._code");
    let new = current(&p, "Bank").await;
    sell_by(&app, &p, new.id, Some("0012345678902")).await;

    let url = p.path(&format!(
        "/payments/taken?from=2020-01-01&method={}",
        old.method_id
    ));
    let page = app.get(url).acting_as(&p.owner).await.assert_inertia();
    let payments = page.prop("payments.data").unwrap().as_array().unwrap();
    let mut ends: Vec<_> = payments
        .iter()
        .map(|payment| payment["account"]["end"].as_str().unwrap())
        .collect();
    ends.sort_unstable();
    assert_eq!(ends, ["5566", "8765"]);
}

#[laravel::test]
async fn f015_as5_2_a_method_that_is_off_keeps_its_code(app: Application) {
    let p = pos().await;
    let method = add_code(&app, &p, "BPI", &example(BPI).content).await;
    change(&app, &p, &method, &[("active", "0")]).await;
    assert_eq!(offered(&app, &p).await, ["GCash"]);
    assert_eq!(row(&app, &p, "BPI").await["code"]["account_end"], "8765");
    change(&app, &p, &method, &[("active", "1")]).await;
    assert_eq!(offered(&app, &p).await, ["BPI", "GCash"]);
    assert_eq!(current(&p, "BPI").await.code_id, method.code_id);
}

#[laravel::test]
async fn f015_as5_3_a_code_of_another_account_needs_a_confirmation(app: Application) {
    let p = pos().await;
    let method = add_code(&app, &p, "Bank", &example(BPI).content).await;
    let content = example(BUSINESS).content;

    let page = read(&app, &p, png(&content), Some(&method)).await;
    page.missing("errors._code")
        .flash("reading.other_account", true);

    for form in [
        vec![("content", &*content)],
        vec![("content", &*content), ("other_account", "0")],
    ] {
        give_code(&app, &p, &method, &form)
            .await
            .equals("errors._code", "other_account")
            .equals("errors.content", OTHER);
        assert_eq!(current(&p, "Bank").await.id, method.id);
    }
    let form = [("content", &*content), ("other_account", "1")];
    give_code(&app, &p, &method, &form)
        .await
        .missing("errors._code");
    assert_eq!(code_of(&current(&p, "Bank").await).await.content, content);
}

/// Another code of the same account is no other account, so there is nothing to confirm.
#[laravel::test]
async fn f015_another_code_of_the_same_account_is_taken_at_once(app: Application) {
    let p = pos().await;
    let method = add_code(&app, &p, "Maya", &example(BUSINESS).content).await;
    let second = example(SAME_BUSINESS).content;
    let page = read(&app, &p, png(&second), Some(&method)).await;
    page.flash("reading.other_account", false);
    give_code(&app, &p, &method, &[("content", &second)])
        .await
        .missing("errors._code");
    assert_eq!(code_of(&current(&p, "Maya").await).await.content, second);
}

#[laravel::test]
async fn f015_an_account_of_another_method_is_not_taken_over(app: Application) {
    let p = pos().await;
    add_code(&app, &p, "Maya", &example(BUSINESS).content).await;
    let bank = add_code(&app, &p, "Bank", &example(BPI).content).await;
    let content = example(SAME_BUSINESS).content;
    let form = [("content", &*content), ("other_account", "1")];
    give_code(&app, &p, &bank, &form)
        .await
        .equals("errors._code", "account_taken")
        .equals("errors.content", "This account is already used by Maya.");
}

#[laravel::test]
async fn f015_as5_4_a_new_code_is_not_tried_yet(app: Application) {
    let p = pos().await;
    let method = add_code(&app, &p, "Maya", &example(BUSINESS).content).await;
    answer(&app, &p, &method, true)
        .await
        .missing("errors._code");
    assert_eq!(current(&p, "Maya").await.takes_amount, Some(true));

    let second = example(SAME_BUSINESS).content;
    give_code(&app, &p, &method, &[("content", &second)]).await;
    assert_eq!(current(&p, "Maya").await.takes_amount, None);
    let row = row(&app, &p, "Maya").await;
    assert_eq!(row["code"]["takes_amount"], json!(null));
    assert_eq!(row["code"]["tried_ms"], json!(null));
}

/// Giving the code that is there already changes nothing, so what was found out stays.
#[laravel::test]
async fn f015_the_same_code_again_changes_nothing(app: Application) {
    let p = pos().await;
    let content = example(BUSINESS).content;
    let method = add_code(&app, &p, "Maya", &content).await;
    answer(&app, &p, &method, true).await;
    let tried = current(&p, "Maya").await;
    give_code(&app, &p, &method, &[("content", &content)])
        .await
        .missing("errors._code");
    assert_eq!(current(&p, "Maya").await.id, tried.id);
    assert_eq!(PaymentCode::query().count().await.unwrap(), 1);
}

#[laravel::test]
async fn f015_as5_5_the_history_says_who_changed_the_code(app: Application) {
    let p = pos().await;
    let old = add_code(&app, &p, "Bank", &example(BPI).content).await;
    let content = example(BUSINESS).content;
    let form = [
        ("content", &*content),
        ("other_account", "1"),
        ("full_name", "Made Up Laundry Shop"),
    ];
    give_code(&app, &p, &old, &form).await;

    let entry = last_entry(old.method_id).await;
    assert_eq!(entry.actor_user_id, Some(p.owner.id));
    let data = entry.data_json();
    assert_eq!(data["changed"], json!(["code_id", "full_name"]));
    assert_eq!(data["code"]["content"], json!(content));
    assert_eq!(data["full_name"], "Made Up Laundry Shop");
}

#[laravel::test]
async fn f015_the_full_name_can_be_changed(app: Application) {
    let p = pos().await;
    let method = add_code(&app, &p, "BPI", &example(BPI).content).await;
    change(&app, &p, &method, &[("full_name", " Rosa Madeup ")])
        .await
        .missing("errors._code");
    let now = current(&p, "BPI").await;
    assert_eq!(now.full_name.as_deref(), Some("Rosa Madeup"));
    assert_eq!(
        last_entry(now.method_id).await.data_json()["changed"],
        json!(["full_name"])
    );
    // Its code has a name of its own, so the typed one can go again.
    change(&app, &p, &method, &[("full_name", "")]).await;
    assert_eq!(current(&p, "BPI").await.full_name, None);
}

#[laravel::test]
async fn f015_a_full_name_belongs_to_a_code(app: Application) {
    let p = pos().await;
    change(&app, &p, &p.gcash, &[("full_name", "Rosa Madeup")])
        .await
        .has("errors.full_name");
    assert_eq!(current(&p, "GCash").await.id, p.gcash.id);

    let content = example(NAMELESS).content;
    let form = [("content", &*content), ("full_name", "Liza Madeup")];
    give_code(&app, &p, &p.gcash, &form).await;
    let method = current(&p, "GCash").await;
    change(&app, &p, &method, &[("full_name", "")])
        .await
        .has("errors.full_name");
    assert_eq!(current(&p, "GCash").await.id, method.id);
}
