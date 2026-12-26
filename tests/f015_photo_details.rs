//! 015 US8: what a sale keeps of its receipt's photo, and what the owner is told about it.

#[path = "f013_common/mod.rs"]
mod f013_common;
mod f015_photos;

use app::models::{PaymentMethodVersion, RefSource};
use f013_common::f010::f003::*;
use f013_common::f010::{Kit, kit, only, record as send, refused, sign_in, stored};
use f013_common::{MINUTE, hour, opening, outcomes};
use f015_photos::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// The kit with `ana` signed in and her shift open; returns her session's token.
async fn selling(app: &Application) -> (Kit, String) {
    let kit = kit().await;
    let token = sign_in(app, "ana").await;
    stored(app, &token, "shift_open", opening()).await;
    (kit, token)
}

/// [`read_from`] for the open shift.
fn read(kit: &Kit, method: &PaymentMethodVersion) -> Value {
    let mut sale = read_from(kit, method, &photo(1));
    sale.as_object_mut().unwrap().remove("shift");
    sale
}

/// The fields the server finds wrong in `sale`.
async fn wrong(app: &Application, token: &str, sale: &Value) -> Vec<String> {
    let response = send(app, token, "sale", sale.clone()).await;
    let body = match response.status().as_u16() {
        422 => response.json(),
        _ => only(&response, "refused"),
    };
    body["errors"]
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect()
}

#[laravel::test]
async fn f015_as8_4_a_corrected_number_shows_what_was_read(app: Application) {
    let (kit, token) = selling(&app).await;
    let mut sale = read(&kit, &kit.pos.gcash);
    sale["reference"] = json!({ "number": NUMBER, "source": "corrected", "read": "0012345678907" });
    let told = stored(&app, &token, "sale", sale).await;
    assert_eq!(told["ref_source"], "corrected");
    assert_eq!(told["photo"], "waiting");

    let made = last_sale().await;
    assert_eq!(made.ref_source, Some(RefSource::Corrected));
    app.get(format!("/shifts/{}", made.shift_id.unwrap()))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
        .equals("sales.0.payments.0.reference", NUMBER)
        .equals("sales.0.payments.0.ref_source", "corrected")
        .equals("sales.0.payments.0.ref_read", "0012345678907")
        .equals("sales.0.payments.0.photo", "waiting");
}

#[laravel::test]
async fn f015_as8_5_the_owner_sees_another_amount_than_the_total(app: Application) {
    let (kit, token) = selling(&app).await;
    stored(&app, &token, "sale", read(&kit, &kit.pos.gcash)).await;
    let mut other = read(&kit, &kit.pos.gcash);
    other["reference"]["number"] = json!("0012345678902");
    other["photo"]["amount_minor"] = json!(10_400);
    stored(&app, &token, "sale", other).await;

    let shift = last_sale().await.shift_id.unwrap();
    let page = app
        .get(format!("/shifts/{shift}"))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia();
    let sales = page.prop("sales");
    let of = |number: &str| {
        let mut sales = sales.unwrap().as_array().unwrap().iter();
        let payment =
            sales.find_map(|s| Some(&s["payments"][0]).filter(|p| p["reference"] == number));
        payment.unwrap()
    };
    let differs = of("0012345678902");
    assert_eq!(differs["amount"]["minor"], 3_000);
    assert_eq!(differs["receipt"]["amount"]["minor"], 10_400);
    assert_eq!(differs["doubts"][0]["short"], "Receipt says ₱104.00");
    assert_eq!(of(NUMBER)["doubts"], json!([]));
}

#[laravel::test]
async fn f015_as8_6_a_read_number_pays_one_sale(app: Application) {
    let (kit, token) = selling(&app).await;
    let bpi = kit.pos.method("BPI").await;
    stored(&app, &token, "sale", read(&kit, &kit.pos.gcash)).await;
    refused(&app, &token, "sale", read(&kit, &bpi), "reference_used").await;
    assert_eq!(count("sales").await, 1);
}

#[laravel::test]
async fn f015_the_source_and_the_photo_must_fit(app: Application) {
    let (kit, token) = selling(&app).await;
    let right = read(&kit, &kit.pos.gcash);
    let corrected = |read: Value| json!({ "number": NUMBER, "source": "corrected", "read": read });
    let cases: [(&str, Value, &str); 8] = [
        ("photo", Value::Null, "photo"),
        (
            "photo",
            json!({ "sha256": "AB".repeat(32) }),
            "photo.sha256",
        ),
        ("photo", json!({ "sha256": "ab" }), "photo.sha256"),
        (
            "photo",
            json!({ "sha256": "ab".repeat(32), "amount_minor": -1 }),
            "photo.amount_minor",
        ),
        ("reference", corrected(Value::Null), "reference.read"),
        ("reference", corrected(json!("   ")), "reference.read"),
        (
            "reference",
            corrected(json!("9".repeat(65))),
            "reference.read",
        ),
        (
            "reference",
            json!({ "number": NUMBER, "source": "guessed" }),
            "data",
        ),
    ];
    for (field, value, named) in cases {
        let mut sale = right.clone();
        sale[field] = value;
        assert_eq!(wrong(&app, &token, &sale).await, [named], "{}", sale[field]);
    }
    // A typed number may have a photo: the attendant took one and nothing could be read (AS8-3).
    let mut typed = right.clone();
    typed["reference"]["source"] = json!("typed");
    typed["photo"] = json!({ "sha256": sha(&photo(1)) });
    stored(&app, &token, "sale", typed).await;
    let made = last_sale().await;
    assert_eq!(made.photo_sha256, Some(sha(&photo(1))));
    assert_eq!(made.amount_read_minor, None);
}

#[laravel::test]
async fn f015_a_method_without_a_reference_takes_no_photo(app: Application) {
    let (kit, token) = selling(&app).await;
    let owner = &kit.pos.owner;
    let voucher = method_of(&kit.pos.shop, owner, "Voucher", |v| v.without_reference()).await;
    let mut sale = read(&kit, &voucher);
    sale.as_object_mut().unwrap().remove("reference");
    assert_eq!(wrong(&app, &token, &sale).await, ["photo"]);
}

/// The photo itself has no entry of its own: its hash is in the sale's.
#[laravel::test]
async fn f015_the_photos_hash_is_in_the_history(app: Application) {
    let (kit, token) = selling(&app).await;
    stored(&app, &token, "sale", read(&kit, &kit.pos.gcash)).await;
    let entry = last_entry(last_sale().await.id).await;
    let data: Value = serde_json::from_str(&entry.data).unwrap();
    assert_eq!(data["photo_sha256"], json!(sha(&photo(1))), "{data}");
    assert_eq!(data["ref_source"], "read");
    assert_eq!(data["amount_read_minor"], 3_000);
}

/// A held sale is shown with the same marks as a stored one.
#[laravel::test]
async fn f015_a_held_sale_shows_its_marks(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let mut again = read_from(&kit, &kit.pos.gcash, &photo(2));
    again["reference"] =
        json!({ "number": NUMBER, "source": "corrected", "read": "0012345678907" });
    again["photo"]["amount_minor"] = json!(10_400);
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        sale_record(&kit, &ana, from, &photo(1)),
        ana.record(3, "sale", from + 2 * MINUTE, again),
    ];
    assert_eq!(
        outcomes(&app, &sent).await,
        ["stored", "stored", "reference_used"]
    );
    app.get(kit.pos.path("/held"))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
        .equals("open.0.content.method.name", "GCash")
        .equals("open.0.content.reference", NUMBER)
        .equals("open.0.content.ref_source", "corrected")
        .equals("open.0.content.ref_read", "0012345678907")
        .equals("open.0.content.receipt_amount.minor", 10_400)
        .equals("open.0.content.photo", "waiting");
}
