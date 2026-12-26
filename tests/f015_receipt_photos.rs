//! 015 US8 on the server: a photo of a receipt arrives after its sale, once, and is shown to the
//! owner and, while the shift is open, to the attendant who recorded the sale.

#[path = "f013_common/mod.rs"]
mod f013_common;
mod f015_photos;

use app::models::{PhoneRecord, ReceiptPhoto, Sale, Shift};
use app::services::{AuditGate, receipt_photos};
use f013_common::f010::f003::*;
use f013_common::f010::{Kit, PHONE_TOKEN, api_get, kit, sign_in, stored};
use f013_common::{
    SECOND_TOKEN, Signed, counted, hour, key, opening, outcomes, sachets, second_tablet, sign_in_on,
};
use f015_photos::*;
use laravel::db;
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use serde_json::Value;

/// A sale with `photo(1)` in ana's open shift, sent by the tablet; the photo itself is not.
async fn sold(app: &Application) -> (Kit, Signed, i64, Sale) {
    let (kit, ana, from) = hour(app).await;
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        sale_record(&kit, &ana, from, &photo(1)),
    ];
    assert_eq!(outcomes(app, &sent).await, ["stored", "stored"]);
    (kit, ana, from, last_sale().await)
}

/// The photo's state in the owner's page of the sale's shift.
async fn state_for_owner(app: &Application, kit: &Kit, sale: &Sale) -> Value {
    let shift = sale.shift_id.unwrap();
    let page = app
        .get(format!("/shifts/{shift}"))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia();
    page.prop("sales.0.payments.0.photo")
        .cloned()
        .unwrap_or_default()
}

async fn stored_photo() -> ReceiptPhoto {
    ReceiptPhoto::query().first_or_fail().await.unwrap()
}

async fn code(request: TestRequest, status: u16) -> String {
    let response = request.await;
    response.assert_status(status);
    let body: Value = response.json();
    body["code"].as_str().unwrap_or_default().to_owned()
}

#[laravel::test]
async fn f015_a_photo_is_stored_once(app: Application) {
    let disk = storage::fake("receipts").unwrap();
    sold(&app).await;
    deliver(&app, PHONE_TOKEN, 2, &photo(1))
        .await
        .assert_status(201);
    deliver(&app, PHONE_TOKEN, 2, &photo(1))
        .await
        .assert_status(200);
    assert_eq!(count("receipt_photos").await, 1);
    disk.assert_contents(&stored_photo().await.path, photo(1))
        .await;
}

#[laravel::test]
async fn f015_a_photo_needs_a_sale_of_that_tablet(app: Application) {
    let _disk = storage::fake("receipts").unwrap();
    let (kit, ..) = sold(&app).await;
    second_tablet(&kit).await;
    let unknown = deliver(&app, PHONE_TOKEN, 9, &photo(1));
    assert_eq!(code(unknown, 404).await, "sale_unknown");
    let of_another = deliver(&app, SECOND_TOKEN, 2, &photo(1));
    assert_eq!(code(of_another, 404).await, "sale_unknown");
    deliver(&app, "not-a-tablet", 2, &photo(1))
        .await
        .assert_status(401);
    assert_eq!(count("receipt_photos").await, 0);
}

/// The copy has that sale, so the tablet has nothing to wait for.
#[laravel::test]
async fn f017_as3_3_a_photo_of_a_sale_from_before_a_rebuild_is_not_needed(app: Application) {
    let _disk = storage::fake("receipts").unwrap();
    let (kit, ..) = sold(&app).await;
    let (phone, key) = (kit.phone.id, key(9));
    db::query!("INSERT INTO earlier_records (phone_id, record_key) VALUES ({phone}, {key})")
        .insert()
        .await
        .unwrap();
    let late = deliver(&app, PHONE_TOKEN, 9, &photo(1));
    assert_eq!(code(late, 410).await, "not_needed");
}

#[laravel::test]
async fn f015_another_photo_than_the_sales_is_refused(app: Application) {
    let _disk = storage::fake("receipts").unwrap();
    sold(&app).await;
    let other = deliver(&app, PHONE_TOKEN, 2, &photo(200));
    assert_eq!(code(other, 409).await, "photo_differs");
    assert_eq!(count("receipt_photos").await, 0);
}

#[laravel::test]
async fn f015_only_a_jpeg_of_at_most_1_mb_is_taken(app: Application) {
    let _disk = storage::fake("receipts").unwrap();
    sold(&app).await;
    let mut large = photo(1);
    large.resize(1_100_000, 0);
    let png = Attachment::fake_image("receipt.png", 32, 48);
    let not_a_photo = app
        .post("/api/attendant/v1/receipt-photos")
        .header("x-wattlark-app", f013_common::f010::APP)
        .header("x-wattlark-phone", PHONE_TOKEN)
        .form([("key", key(2))])
        .attach("photo", png);
    for request in [deliver(&app, PHONE_TOKEN, 2, &large), not_a_photo] {
        let response = request.await;
        response.assert_status(422);
        let body: Value = response.json();
        assert!(body["errors"]["photo"].is_array(), "{body}");
    }
}

#[laravel::test]
async fn f015_a_sale_without_a_photo_needs_none(app: Application) {
    let _disk = storage::fake("receipts").unwrap();
    let (kit, ana, from) = hour(&app).await;
    let mut typed = sachets(&kit, 1);
    f013_common::by_gcash(&kit, &mut typed, NUMBER);
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from, sachets(&kit, 1)),
        ana.record(3, "sale", from, typed),
    ];
    assert_eq!(outcomes(&app, &sent).await, ["stored"; 3]);
    for seq in [2, 3] {
        let request = deliver(&app, PHONE_TOKEN, seq, &photo(1));
        assert_eq!(code(request, 410).await, "not_needed");
    }
}

#[laravel::test]
async fn f015_a_photo_waits_for_its_held_sale(app: Application) {
    let _disk = storage::fake("receipts").unwrap();
    let (kit, ana, from, _) = sold(&app).await;
    // The same number again: held until the owner decides.
    let held = |seq| {
        let again = read_from(&kit, &kit.pos.gcash, &photo(2));
        ana.record(seq, "sale", from + 1, again)
    };
    assert_eq!(
        outcomes(&app, &[held(3), held(4)]).await,
        ["reference_used"; 2]
    );
    let waiting = deliver(&app, PHONE_TOKEN, 3, &photo(2));
    assert_eq!(code(waiting, 404).await, "sale_unknown");

    decide(&app, &kit, 3, &[("outcome", "accept"), ("anyway", "1")]).await;
    decide(&app, &kit, 4, &[("outcome", "refuse")]).await;
    deliver(&app, PHONE_TOKEN, 3, &photo(2))
        .await
        .assert_status(201);
    let refused = deliver(&app, PHONE_TOKEN, 4, &photo(2));
    assert_eq!(code(refused, 410).await, "not_needed");

    // The owner's list names the sale it became, to open its photo.
    let accepted = Sale::recorded_on(kit.phone.id, &key(3)).await.unwrap();
    app.get(kit.pos.path("/held"))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
        .satisfies("decided", |decided: Value| {
            let mut shown: Vec<_> = decided.as_array().unwrap().iter().collect();
            shown.sort_by_key(|row| row["decision"]["outcome"].to_string());
            shown[0]["content"]["sale_id"] == json!(accepted.unwrap().id)
                && shown[0]["content"]["photo"] == "here"
                && shown[1]["content"]["sale_id"].is_null()
                && shown[1]["content"]["photo"] == "none"
        });
}

async fn decide(app: &Application, kit: &Kit, seq: i64, answer: &[(&str, &str)]) {
    let held = PhoneRecord::query()
        .filter(PhoneRecord::record_key.eq(key(seq)))
        .first_or_fail()
        .await
        .unwrap();
    let mut form = vec![("reason", "Asked ana")];
    form.extend(answer);
    app.post(format!("/held/{}/decision", held.id))
        .acting_as(&kit.pos.owner)
        .form(form)
        .await
        .assert_redirect();
}

/// No money is in a photo, and the sale's own entry already has its hash.
#[laravel::test]
async fn f015_a_photo_arrives_while_the_history_check_fails(app: Application) {
    let _disk = storage::fake("receipts").unwrap();
    sold(&app).await;
    app.swap(AuditGate::new(false));
    deliver(&app, PHONE_TOKEN, 2, &photo(1))
        .await
        .assert_status(201);
}

/// A removed tablet may still deliver what it holds, as with its records.
#[laravel::test]
async fn f015_a_removed_tablet_delivers_its_photos(app: Application) {
    let _disk = storage::fake("receipts").unwrap();
    let (kit, ..) = sold(&app).await;
    app::actions::phones::revoke(kit.pos.owner.id, &kit.phone, app::support::now_ms())
        .await
        .unwrap();
    deliver(&app, PHONE_TOKEN, 2, &photo(1))
        .await
        .assert_status(201);
}

#[laravel::test]
async fn f015_as8_8_the_owner_sees_the_photo_and_which_sales_have_one(app: Application) {
    let _disk = storage::fake("receipts").unwrap();
    let (kit, _, _, sale) = sold(&app).await;
    let owner = &kit.pos.owner;
    assert_eq!(state_for_owner(&app, &kit, &sale).await, "waiting");
    app.get(address(&sale))
        .acting_as(owner)
        .await
        .assert_status(404);

    deliver(&app, PHONE_TOKEN, 2, &photo(1))
        .await
        .assert_status(201);
    assert_eq!(state_for_owner(&app, &kit, &sale).await, "here");
    let shown = app.get(address(&sale)).acting_as(owner).await;
    shown.assert_ok();
    shown.assert_header("content-type", "image/jpeg");
    shown.assert_header("cache-control", "no-store");
    assert_eq!(shown.text(), String::from_utf8_lossy(&photo(1)));

    let list = format!("/payments-taken?shift={}", sale.shift_id.unwrap());
    app.get(kit.pos.path(&list))
        .acting_as(owner)
        .await
        .assert_inertia()
        .equals("payments.data.0.photo", "here")
        .equals("payments.data.0.ref_source", "read");
    app.get(address(&sale)).await.assert_redirect();
}

#[laravel::test]
async fn f015_a_photo_whose_file_is_gone_is_missing(app: Application) {
    let disk = storage::fake("receipts").unwrap();
    let (kit, _, _, sale) = sold(&app).await;
    deliver(&app, PHONE_TOKEN, 2, &photo(1))
        .await
        .assert_status(201);
    disk.delete(&stored_photo().await.path).await.unwrap();
    assert_eq!(state_for_owner(&app, &kit, &sale).await, "missing");
    let response = app.get(address(&sale)).acting_as(&kit.pos.owner).await;
    response.assert_status(404);
}

#[laravel::test]
async fn f015_as8_9_an_attendant_sees_the_photo_only_while_the_shift_is_open(app: Application) {
    let _disk = storage::fake("receipts").unwrap();
    let (kit, ana, from, sale) = sold(&app).await;
    let get = |token: &str| api_get(&app, &app_address(&sale), token);
    get(&ana.token).await.assert_status(404);
    deliver(&app, PHONE_TOKEN, 2, &photo(1))
        .await
        .assert_status(201);

    let shown = get(&ana.token).await;
    shown.assert_ok();
    shown.assert_header("cache-control", "no-store");
    assert_eq!(shown.text(), String::from_utf8_lossy(&photo(1)));
    let shift = api_get(&app, "/shifts/current", &ana.token).await.json();
    assert_eq!(shift["sales"][0]["photo"], "here", "{shift}");

    second_tablet(&kit).await;
    let ben = sign_in_on(&app, SECOND_TOKEN, "ben").await;
    get(&ben.token).await.assert_status(404);
    app.get(format!("/api/attendant/v1{}", app_address(&sale)))
        .header("x-wattlark-app", f013_common::f010::APP)
        .await
        .assert_status(401);

    let closed = ana.record(3, "shift_close", from + 120_000, counted(1, 50_000));
    assert_eq!(outcomes(&app, &[closed]).await, ["stored"]);
    // Closing the shift signed ana out; signed in again, the sale is out of reach.
    let ana = f013_common::sign_in(&app, "ana").await;
    get(&ana.token).await.assert_status(404);
}

/// The owner's sale in the attendant's shift is not the attendant's, with a photo or without.
#[laravel::test]
async fn f015_as8_9_a_sale_of_somebody_else_shows_no_photo(app: Application) {
    let _disk = storage::fake("receipts").unwrap();
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    stored(&app, &token, "shift_open", opening()).await;
    let shift = Shift::open_in(kit.pos.shop.id).await.unwrap().unwrap();
    let sale = f013_common::owner_sells(&kit, Some(&shift)).await;
    let bytes = photo(1).into();
    receipt_photos::keep(&(&sale).into(), bytes, None, sale.ts_ms)
        .await
        .unwrap();
    let response = app.get(address(&sale)).acting_as(&kit.pos.owner).await;
    response.assert_ok();
    let response = api_get(&app, &app_address(&sale), &token).await;
    response.assert_status(404);
    let nothing = format!("/sales/{}/photo", laravel::str::Uuid::nil());
    let response = app.get(nothing).acting_as(&kit.pos.owner).await;
    response.assert_status(404);
}

/// 90 days after the sale nobody asks for its photo any more.
#[laravel::test]
async fn f015_a_photo_older_than_90_days_is_not_needed(app: Application) {
    let _disk = storage::fake("receipts").unwrap();
    sold(&app).await;
    app.travel(91.days());
    let late = deliver(&app, PHONE_TOKEN, 2, &photo(1));
    assert_eq!(code(late, 410).await, "not_needed");
}
