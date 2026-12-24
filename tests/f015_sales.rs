//! 015 FR-001, FR-010 and research R6: what the server takes for a sale paid by a method. Its
//! reference works as in 003, whatever the method.

#[path = "f013_common/mod.rs"]
mod f013_common;

use app::models::{Payment, PaymentMethodVersion, RefSource, Shop};
use f013_common::f010::f003::*;
use f013_common::f010::{Kit, kit, only, record as send, refused, sign_in, stored};
use f013_common::{MINUTE, by_method, hour, key, opening, outcomes, sachets};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const NUMBER: &str = "0012345678901";

fn sale_of(kit: &Kit) -> Value {
    json!({ "payment": "cash", "lines": [{ "item_id": kit.product.id, "quantity": 2,
            "machine_id": null, "shown_minor": 1_500 }] })
}

fn paid_by(kit: &Kit, method: &PaymentMethodVersion, number: &str) -> Value {
    let mut sale = sale_of(kit);
    by_method(&mut sale, method, number);
    sale
}

/// The kit with `ana` signed in and her shift open; returns her session's token.
async fn selling(app: &Application) -> (Kit, String) {
    let kit = kit().await;
    let token = sign_in(app, "ana").await;
    stored(app, &token, "shift_open", opening()).await;
    (kit, token)
}

/// The fields that `sale` was refused for, by its form (`422`) or by a rule.
async fn wrong(app: &Application, token: &str, sale: Value) -> Vec<String> {
    let response = send(app, token, "sale", sale).await;
    let body = match response.status().as_u16() {
        422 => response.json(),
        _ => only(&response, "refused"),
    };
    assert_eq!(body["code"], "invalid", "{body}");
    body["errors"]
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect()
}

#[laravel::test]
async fn f015_a_sale_keeps_the_version_it_was_made_with(app: Application) {
    let (kit, token) = selling(&app).await;
    let bpi = kit.pos.method("BPI").await;
    stored(&app, &token, "sale", paid_by(&kit, &bpi, NUMBER)).await;
    let renamed = kit.pos.changed(&bpi, "BPI Savings", true).await;

    let sale = last_sale().await;
    assert_eq!(sale.payment, Payment::Method);
    assert_eq!(sale.payment_version_id, Some(bpi.id));
    assert_eq!(sale.payment_ref.as_deref(), Some(NUMBER));
    assert_eq!(sale.ref_source, Some(RefSource::Typed));
    assert_ne!(renamed.id, bpi.id);
}

/// Research R6: what the attendant saw when the customer paid is what counts.
#[laravel::test]
async fn f015_a_version_that_is_no_longer_current_is_accepted(app: Application) {
    let (kit, token) = selling(&app).await;
    let bpi = kit.pos.method("BPI").await;
    let renamed = kit.pos.changed(&bpi, "BPI Savings", true).await;
    kit.pos.changed(&renamed, "BPI Savings", false).await;

    stored(&app, &token, "sale", paid_by(&kit, &bpi, "BPI0001")).await;
    assert_eq!(last_sale().await.payment_version_id, Some(bpi.id));
    stored(&app, &token, "sale", paid_by(&kit, &renamed, "BPI0002")).await;
    assert_eq!(last_sale().await.payment_version_id, Some(renamed.id));
}

#[laravel::test]
async fn f015_a_method_of_another_shop_is_refused(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let shop = Shop::factory().create().await.unwrap();
    let theirs = method_of(&shop, &kit.pos.owner, "BPI", |v| v).await;
    let token = &ana.token;
    stored(&app, token, "shift_open", opening()).await;
    assert_eq!(
        wrong(&app, token, paid_by(&kit, &theirs, NUMBER)).await,
        ["version_id"]
    );

    let mut late = sachets(&kit, 2);
    by_method(&mut late, &theirs, NUMBER);
    let sent = [
        ana.record(2, "shift_open", from, opening()),
        ana.record(3, "sale", from + MINUTE, late),
    ];
    assert_eq!(outcomes(&app, &sent).await[1], "cannot_store");
    assert_eq!(count("sales").await, 0, "{}", key(3));
}

#[laravel::test]
async fn f015_a_method_needs_the_reference_it_asks_for(app: Application) {
    let (kit, token) = selling(&app).await;
    let bpi = kit.pos.method("BPI").await;
    let mut without = paid_by(&kit, &bpi, NUMBER);
    without.as_object_mut().unwrap().remove("reference");
    assert_eq!(wrong(&app, &token, without).await, ["reference"]);
    for bad in ["12345", "GC-2026-12", &"9".repeat(33)] {
        let sale = paid_by(&kit, &bpi, bad);
        assert_eq!(wrong(&app, &token, sale).await, ["reference"], "{bad}");
    }
    stored(&app, &token, "sale", paid_by(&kit, &bpi, " 001234567 ")).await;
    let sale = last_sale().await;
    assert_eq!(sale.payment_ref.as_deref(), Some("001234567"));
}

#[laravel::test]
async fn f015_a_method_that_asks_for_no_reference_takes_none(app: Application) {
    let (kit, token) = selling(&app).await;
    let owner = &kit.pos.owner;
    let voucher = method_of(&kit.pos.shop, owner, "Voucher", |v| v.without_reference()).await;
    let with = paid_by(&kit, &voucher, NUMBER);
    assert_eq!(wrong(&app, &token, with.clone()).await, ["reference"]);

    let mut without = with;
    without.as_object_mut().unwrap().remove("reference");
    stored(&app, &token, "sale", without).await;
    let sale = last_sale().await;
    assert_eq!(sale.payment_version_id, Some(voucher.id));
    assert_eq!((sale.payment_ref, sale.ref_source), (None, None));
}

#[laravel::test]
async fn f015_cash_takes_no_method_and_no_reference(app: Application) {
    let (kit, token) = selling(&app).await;
    let mut cash = paid_by(&kit, &kit.pos.gcash, NUMBER);
    cash["payment"] = json!("cash");
    let mut fields = wrong(&app, &token, cash).await;
    fields.sort();
    assert_eq!(fields, ["reference", "version_id"]);

    let mut unnamed = paid_by(&kit, &kit.pos.gcash, NUMBER);
    unnamed.as_object_mut().unwrap().remove("version_id");
    assert_eq!(wrong(&app, &token, unnamed).await, ["version_id"]);
}

/// Where the number comes from is kept with it; only a photo can have been read.
#[laravel::test]
async fn f015_a_read_number_needs_its_photo(app: Application) {
    let (kit, token) = selling(&app).await;
    let photo = json!({ "sha256": "ab".repeat(32), "amount_minor": 3_100 });
    let corrected = json!({ "number": NUMBER, "source": "corrected", "read": "0012345678907" });
    let mut sale = paid_by(&kit, &kit.pos.gcash, NUMBER);
    sale["reference"] = corrected;
    assert_eq!(wrong(&app, &token, sale.clone()).await, ["photo"]);

    sale["photo"] = photo.clone();
    stored(&app, &token, "sale", sale.clone()).await;
    let made = last_sale().await;
    assert_eq!(made.ref_source, Some(RefSource::Corrected));
    assert_eq!(made.ref_read.as_deref(), Some("0012345678907"));
    assert_eq!(made.photo_sha256, Some("ab".repeat(32)));
    assert_eq!(made.amount_read_minor, Some(3_100));

    for (source, read) in [("corrected", Value::Null), ("read", json!("0012345678907"))] {
        sale["reference"] = json!({ "number": "BPI0002", "source": source, "read": read });
        let fields = wrong(&app, &token, sale.clone()).await;
        assert_eq!(fields, ["reference.read"], "{source}");
    }
    let mut cash = sale_of(&kit);
    cash["photo"] = photo;
    assert_eq!(wrong(&app, &token, cash).await, ["photo"]);
}

/// AS2-8 on the server: one number pays one sale, whatever the method; a void frees it.
#[laravel::test]
async fn f015_as2_8_a_used_reference_is_refused_whatever_the_method(app: Application) {
    let (kit, token) = selling(&app).await;
    let bpi = kit.pos.method("BPI").await;
    stored(&app, &token, "sale", paid_by(&kit, &kit.pos.gcash, NUMBER)).await;
    let first = last_sale().await;
    let again = || paid_by(&kit, &bpi, NUMBER);
    let body = refused(&app, &token, "sale", again(), "reference_used").await;
    let told = body["errors"]["reference"][0].as_str().unwrap();
    assert!(told.contains("₱30.00"), "{told}");

    void(&kit.pos, &first, None).await;
    stored(&app, &token, "sale", again()).await;
    assert_eq!(count("sales").await, 2);
}
