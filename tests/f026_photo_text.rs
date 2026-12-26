//! 026 US5, FR-022: the text of a receipt's photo is kept beside the photo, as long as the photo, and
//! nobody is given it (contracts/attendant-api.md `POST receipt-photos`).

#[path = "f013_common/mod.rs"]
mod f013_common;
mod f015_photos;

use std::sync::Arc;

use app::models::{AuditEntry, ReceiptDetail, ReceiptPhoto, Sale};
use app::services::Clock;
use app::support::fake::ManualClock;
use app::support::now_ms;
use f013_common::f010::{APP, Kit, PHONE_TOKEN, api_get, sign_in};
use f013_common::{hour, key, opening, outcomes};
use f015_photos::*;
use laravel::http::client::Attachment;
use laravel::storage::{self, Disk};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

const LINES: &str = "Sent via GCash\nL*** S.\nRef No. 7AD1 40EC B92F";

/// Ana's sale with `photo(1)`, whose account was read.
async fn sold(app: &Application) -> (Kit, Sale) {
    let (kit, ana, from) = hour(app).await;
    let mut sale = sale_record(&kit, &ana, from, &photo(1));
    sale["data"]["photo"]["receipt"] = json!({ "account": "********4471" });
    let sent = [ana.record(1, "shift_open", from, opening()), sale];
    assert_eq!(outcomes(app, &sent).await, ["stored", "stored"]);
    (kit, Sale::query().first_or_fail().await.unwrap())
}

async fn deliver_with(app: &Application, text: &str) -> TestResponse {
    let picture = Attachment::from_data(photo(1), "receipt.jpg");
    app.post("/api/attendant/v1/receipt-photos")
        .header("x-wattlark-app", APP)
        .header("x-wattlark-phone", PHONE_TOKEN)
        .form([("key", key(2)), ("text", text.to_owned())])
        .attach("photo", picture)
        .await
}

/// Where the photo of the sale is, and its text.
async fn paths() -> [String; 2] {
    let photo = ReceiptPhoto::query().first_or_fail().await.unwrap().path;
    let text = photo.replace(".jpg", ".txt");
    assert_ne!(photo, text);
    [photo, text]
}

async fn text(disk: &Disk) -> String {
    let [_, text] = paths().await;
    String::from_utf8(disk.get(&text).await.unwrap().to_vec()).unwrap()
}

#[laravel::test]
async fn f026_as5_8_the_text_is_kept_with_the_photo(app: Application) {
    let disk = storage::fake("receipts").unwrap();
    sold(&app).await;
    deliver_with(&app, LINES).await.assert_status(201);
    assert_eq!(text(&disk).await, LINES);
    // Sent twice, it keeps what it had.
    deliver_with(&app, "Something else")
        .await
        .assert_status(200);
    assert_eq!(text(&disk).await, LINES);
}

#[laravel::test]
async fn f026_as5_8_a_photo_without_a_text(app: Application) {
    let disk = storage::fake("receipts").unwrap();
    sold(&app).await;
    let first = deliver(&app, PHONE_TOKEN, 2, &photo(1)).await;
    first.assert_status(201);
    let [picture, text] = paths().await;
    disk.assert_exists(&picture).await;
    disk.assert_missing(&text).await;
    deliver_with(&app, LINES).await.assert_status(200);
    disk.assert_missing(&text).await;
}

#[laravel::test]
async fn f026_as5_8_a_long_text_is_cut(app: Application) {
    let disk = storage::fake("receipts").unwrap();
    sold(&app).await;
    // Its 20,480th byte is in the middle of a letter.
    let long = format!("a{}", "é".repeat(15_000));
    deliver_with(&app, &long).await.assert_status(201);
    let kept = text(&disk).await;
    assert_eq!(kept.len(), 20_479);
    assert!(long.starts_with(&kept));
}

#[laravel::test]
async fn f026_fr022_nobody_is_given_the_text(app: Application) {
    let _disk = storage::fake("receipts").unwrap();
    let (kit, sale) = sold(&app).await;
    deliver_with(&app, LINES).await.assert_status(201);
    let [_, path] = paths().await;
    let shop = kit.pos.shop.id;
    for page in [
        address(&sale),
        format!("/shifts/{}", sale.shift_id.unwrap()),
        format!("/shops/{shop}/queue"),
        format!("/storage/{path}"),
        format!("/receipts/{path}"),
    ] {
        let answer = app.get(&page).acting_as(&kit.pos.owner).await;
        let body = answer.text();
        assert!(!body.contains("7AD1 40EC"), "{page}");
    }
    let token = sign_in(&app, "ana").await;
    for page in [app_address(&sale), "/shifts/current".to_owned()] {
        let answer = api_get(&app, &page, &token).await;
        answer.assert_ok();
        let body = answer.text();
        assert!(!body.contains("7AD1 40EC"), "{page}");
    }
    let history = AuditEntry::query().get().await.unwrap();
    assert!(history.iter().all(|e| !e.data.contains("7AD1 40EC")));
}

/// The daily task as it runs `days` after now.
async fn days_later(app: &Application, days: i64) {
    app.travel(days.days());
    app.swap_as(Arc::new(ManualClock::new(now_ms())) as Arc<dyn Clock>);
    app.tick("retention").await.unwrap();
}

#[laravel::test]
async fn f026_sc009_after_90_days_photo_and_text_are_gone(app: Application) {
    let disk = storage::fake("receipts").unwrap();
    sold(&app).await;
    deliver_with(&app, LINES).await.assert_status(201);
    let paths = paths().await;
    days_later(&app, 89).await;
    for path in &paths {
        disk.assert_exists(path).await;
    }
    days_later(&app, 2).await;
    for path in &paths {
        disk.assert_missing(path).await;
    }
    let detail = ReceiptDetail::query().first_or_fail().await.unwrap();
    assert_eq!(detail.account.as_deref(), Some("********4471"));
}
