//! 015 US3: before the amount is put in a code, the owner tries it with one of ₱1.00.

mod f003_common;
mod f015_common;
mod f015_owner;

use app::models::PaymentMethodVersion;
use f003_common::*;
use f015_common::*;
use f015_owner::*;
use laravel::testing::prelude::*;
use serde_json::json;

fn trial(method: &PaymentMethodVersion) -> String {
    format!("/payment-methods/{}/code-trial", method.method_id)
}

/// The text of the code for a total of ₱140.00.
async fn shown(app: &Application, p: &Pos, method: &PaymentMethodVersion) -> String {
    let url = format!(
        "/payment-methods/{}/code?amount_minor=14000",
        method.method_id
    );
    let svg = app.get(url).acting_as(&p.owner).await;
    svg.assert_ok();
    read_back(&svg.text())
}

#[laravel::test]
async fn f015_as3_1_an_untried_code_is_shown_without_the_amount(app: Application) {
    let p = pos().await;
    let code = example(BUSINESS);
    let method = add_code(&app, &p, "Maya", &code.content).await;
    assert_eq!(shown(&app, &p, &method).await, code.content);
    let row = row(&app, &p, "Maya").await;
    assert_eq!(row["code"]["takes_amount"], json!(null));
}

#[laravel::test]
async fn f015_the_trial_shows_the_code_with_one_peso(app: Application) {
    let p = pos().await;
    let code = example(BUSINESS);
    let method = add_code(&app, &p, "Maya", &code.content).await;
    let svg = app.get(trial(&method)).acting_as(&p.owner).await;
    svg.assert_ok()
        .assert_header("content-type", "image/svg+xml")
        .assert_header("cache-control", "no-store");
    assert_eq!(read_back(&svg.text()), code.with_amount["100"]);

    app.get(trial(&p.gcash))
        .acting_as(&p.owner)
        .await
        .assert_not_found();
}

#[laravel::test]
async fn f015_as3_2_after_yes_the_amount_is_in_the_code(app: Application) {
    let p = pos().await;
    let code = example(BUSINESS);
    let method = add_code(&app, &p, "Maya", &code.content).await;
    let page = answer(&app, &p, &method, true).await;
    page.missing("errors._code")
        .flash("success", "Maya now shows the amount in its code.");
    assert_eq!(shown(&app, &p, &method).await, code.with_amount["14000"]);

    let row = row(&app, &p, "Maya").await;
    assert_eq!(row["code"]["takes_amount"], json!(true));
    assert!(row["code"]["tried_ms"].is_i64());
    let data = last_entry(method.method_id).await.data_json();
    assert_eq!(data["changed"], json!(["takes_amount"]));
}

#[laravel::test]
async fn f015_as3_3_after_no_the_code_stays_plain(app: Application) {
    let p = pos().await;
    let code = example(BUSINESS);
    let method = add_code(&app, &p, "Maya", &code.content).await;
    answer(&app, &p, &method, false)
        .await
        .flash("success", "Maya shows its code without the amount.");
    assert_eq!(shown(&app, &p, &method).await, code.content);
    let row = row(&app, &p, "Maya").await;
    assert_eq!(row["code"]["takes_amount"], json!(false));
}

#[laravel::test]
async fn f015_as3_4_a_later_answer_counts(app: Application) {
    let p = pos().await;
    let code = example(BUSINESS);
    let method = add_code(&app, &p, "Maya", &code.content).await;
    for worked in [true, false, true] {
        answer(&app, &p, &method, worked).await;
        let expected = match worked {
            true => &code.with_amount["14000"],
            false => &code.content,
        };
        assert_eq!(shown(&app, &p, &method).await, *expected);
    }
}

/// The day of the answer stays when something else about the method changes.
#[laravel::test]
async fn f015_a_changed_name_keeps_the_answer_and_its_day(app: Application) {
    let p = pos().await;
    let method = add_code(&app, &p, "Maya", &example(BUSINESS).content).await;
    answer(&app, &p, &method, true).await;
    let tried = row(&app, &p, "Maya").await["code"]["tried_ms"].clone();
    app.travel(3.days());
    change(&app, &p, &method, &[("name", "Maya shop")]).await;
    let row = row(&app, &p, "Maya shop").await;
    assert_eq!(row["code"]["tried_ms"], tried);
    assert_eq!(row["code"]["takes_amount"], json!(true));
}

/// The answer is for the code the owner scanned, which another window may have replaced.
#[laravel::test]
async fn f015_an_answer_for_a_replaced_code_is_refused(app: Application) {
    let p = pos().await;
    let old = add_code(&app, &p, "Maya", &example(BUSINESS).content).await;
    let content = example(SAME_BUSINESS).content;
    give_code(&app, &p, &old, &[("content", &content)]).await;
    answer(&app, &p, &old, true)
        .await
        .equals("errors._code", "code_replaced")
        .equals(
            "errors.worked",
            "The code was replaced meanwhile. Try the new one.",
        );
    assert_eq!(current(&p, "Maya").await.takes_amount, None);
}
