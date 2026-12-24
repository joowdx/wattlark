//! 015 US1: the owner gives a picture of a code and sees what it says. Nothing is stored until
//! they confirm, and a picture that cannot be used is refused with the reason.

mod f003_common;
mod f015_common;
mod f015_owner;

use f003_common::*;
use f015_common::*;
use f015_owner::*;
use futures::TryStreamExt;
use laravel::inertia::AssertablePage;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// How much the shop's tables hold; a reading must not change it.
async fn stored() -> Vec<i64> {
    let mut counts = vec![];
    for table in [
        "payment_methods",
        "payment_codes",
        "payment_method_versions",
        "audit_log",
        "receipt_photos",
    ] {
        counts.push(count(table).await);
    }
    counts
}

fn refused(page: &AssertablePage, code: &str, said: &str) {
    assert_eq!(page.prop("errors._code"), Some(&json!(code)), "{said}");
    assert_eq!(page.prop("errors.picture"), Some(&json!(said)));
}

/// The page got `expected` as what the picture says.
fn reading(page: &AssertablePage, expected: Value) {
    page.missing("errors._code").flash("reading", expected);
}

#[laravel::test]
async fn f015_as1_1_a_codes_details_are_shown_and_nothing_is_stored(app: Application) {
    let disk = storage::fake("receipts").unwrap();
    let p = pos().await;
    let before = stored().await;
    for what in [PERSONAL, BUSINESS] {
        let code = example(what);
        let page = read(&app, &p, png(&code.content), None).await;
        reading(
            &page,
            json!({
                "content": code.content,
                "kind": code.kind,
                "bank": { "id": code.bank_id, "name": code.suggested_name },
                "account_end": code.account_end,
                "account_name": code.account_name,
                "other_account": false,
            }),
        );
    }
    assert_eq!(stored().await, before);
    let kept: Vec<String> = disk.all_files("").try_collect().await.unwrap();
    assert!(kept.is_empty(), "{kept:?}");
}

/// A bank nobody taught the system about is used like any other, without a change to it.
#[laravel::test]
async fn f015_sc002_a_code_of_an_unknown_bank_is_added_and_used(app: Application) {
    let p = pos().await;
    let code = example(UNKNOWN_BANK);
    let page = read(&app, &p, png(&code.content), None).await;
    let bank = json!({ "id": "ZZQQPHM1XXX", "name": null });
    page.flash("reading.bank", bank);

    let method = add_code(&app, &p, "Island Bank", &code.content).await;
    assert!(offered(&app, &p).await.contains(&"Island Bank".to_owned()));
    sell_by(&app, &p, method.id, Some("0012345678901")).await;
}

#[laravel::test]
async fn f015_as1_2_a_bank_without_a_name_needs_one_typed(app: Application) {
    let p = pos().await;
    let content = example(UNKNOWN_BANK).content;
    let form = [
        ("name", ""),
        ("asks_reference", "1"),
        ("content", &*content),
    ];
    add(&app, &p, &form).await.has("errors.name");
    assert_eq!(count("payment_codes").await, 0);
    add_code(&app, &p, "Island Bank", &content).await;
    assert_eq!(
        row(&app, &p, "Island Bank").await["code"]["bank"],
        json!({ "id": "ZZQQPHM1XXX", "name": null })
    );
}

#[laravel::test]
async fn f015_as1_4_a_picture_without_a_readable_code_is_refused(app: Application) {
    let p = pos().await;
    let blank = image::GrayImage::from_pixel(200, 200, image::Luma([255]));
    let page = read(&app, &p, encoded(&blank, image::ImageFormat::Png), None).await;
    let said = "No QR code could be read from this picture.";
    refused(&page, "unreadable", said);
}

#[laravel::test]
async fn f015_a_file_that_is_no_picture_or_too_large_is_refused(app: Application) {
    let p = pos().await;
    let mut large = png(&example(BUSINESS).content);
    large.resize(8 * 1024 * 1024 + 1, 0);
    for file in [b"not a picture".to_vec(), large] {
        let page = read(&app, &p, file, None).await;
        let said = "Use a PNG, JPEG or WebP picture of at most 8 MB.";
        refused(&page, "bad_picture", said);
    }
    let nothing = app
        .post(p.path("/payment-code-readings"))
        .acting_as(&p.owner)
        .from(&p.path("/payment-methods"))
        .follow_redirects()
        .await;
    nothing.assert_inertia().has("errors.picture");
}

#[laravel::test]
async fn f015_a_picture_with_two_codes_is_refused(app: Application) {
    let p = pos().await;
    let left = drawn(&example(BUSINESS).content, 6);
    let right = drawn(&example(PERSONAL).content, 6);
    let (width, height) = (
        left.width() + right.width(),
        left.height().max(right.height()),
    );
    let mut both = image::GrayImage::from_pixel(width, height, image::Luma([255]));
    image::imageops::replace(&mut both, &left, 0, 0);
    image::imageops::replace(&mut both, &right, i64::from(left.width()), 0);
    let page = read(&app, &p, encoded(&both, image::ImageFormat::Png), None).await;
    let said = "This picture has more than one QR code. Use a picture with one.";
    refused(&page, "two_codes", said);
}

/// Every example code of `reason` is refused with `said`.
async fn all_refused(app: &Application, reason: &str, said: &str) {
    let p = pos().await;
    let before = stored().await;
    let codes = examples().refused.into_iter();
    let codes: Vec<_> = codes.filter(|code| code.reason == reason).collect();
    assert!(!codes.is_empty());
    for code in codes {
        // No picture can hold the empty text or one longer than a payment code may be.
        if code.content.is_empty() || code.content.len() > 512 {
            continue;
        }
        let page = read(app, &p, png(&code.content), None).await;
        refused(&page, reason, said);
    }
    assert_eq!(stored().await, before);
}

#[laravel::test]
async fn f015_as1_5_a_code_that_is_no_payment_code_is_refused(app: Application) {
    let said = "This is not a payment code. If it is an old GCash or Maya code, get the newer one \
                from the app.";
    all_refused(&app, "not_payment_code", said).await;
}

#[laravel::test]
async fn f015_as1_5_a_code_of_another_country_is_refused(app: Application) {
    let said = "This payment code is not for the Philippines and pesos.";
    all_refused(&app, "not_philippine", said).await;
}

#[laravel::test]
async fn f015_as1_5_a_code_of_another_scheme_is_refused(app: Application) {
    let said = "This code is neither a personal (InstaPay) nor a business (QR Ph) code.";
    all_refused(&app, "unknown_kind", said).await;
}

#[laravel::test]
async fn f015_a_code_without_a_bank_or_an_account_is_refused(app: Application) {
    let said = "This code does not name a bank and an account.";
    all_refused(&app, "no_account", said).await;
}

#[laravel::test]
async fn f015_as1_6_a_changed_code_is_refused(app: Application) {
    let said = "This code is damaged or was changed: its check digits do not match.";
    all_refused(&app, "damaged", said).await;
}

#[laravel::test]
async fn f015_as1_7_a_code_for_one_payment_is_refused(app: Application) {
    let said = "This code is for one payment. Use the account's reusable code, without an amount.";
    all_refused(&app, "one_payment", said).await;
}

/// The account counts, not the text: another code of it is the same account. A method that is off
/// still has its account.
#[laravel::test]
async fn f015_as1_8_an_account_another_method_uses_is_refused(app: Application) {
    let p = pos().await;
    let maya = add_code(&app, &p, "Maya shop", &example(BUSINESS).content).await;
    let second = example(SAME_BUSINESS).content;
    let said = "This account is already used by Maya shop.";
    let page = read(&app, &p, png(&second), None).await;
    refused(&page, "account_taken", said);

    change(&app, &p, &maya, &[("active", "0")]).await;
    let page = read(&app, &p, png(&second), None).await;
    refused(&page, "account_taken", said);

    let form = [
        ("name", "Other"),
        ("asks_reference", "1"),
        ("content", &*second),
    ];
    add(&app, &p, &form)
        .await
        .equals("errors._code", "account_taken")
        .equals("errors.content", said);

    // For the method itself it is only another code.
    let page = read(&app, &p, png(&second), Some(&maya)).await;
    page.missing("errors._code");
}

/// An account can be used by another shop of the owner's.
#[laravel::test]
async fn f015_an_account_of_another_shop_is_free(app: Application) {
    let p = pos().await;
    let content = example(BUSINESS).content;
    add_code(&app, &p, "Maya", &content).await;
    let elsewhere = format!("/shops/{}/payment-methods", p.other_shop.id);
    let form = [
        ("name", "Maya"),
        ("asks_reference", "1"),
        ("content", &*content),
    ];
    app.post(&elsewhere)
        .acting_as(&p.owner)
        .from(&elsewhere)
        .form(form)
        .follow_redirects()
        .await
        .assert_inertia()
        .missing("errors._code")
        .has_count("methods", 1);
}
