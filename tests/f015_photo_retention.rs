//! 015 AS8-10 and SC-009: photos of receipts are kept for 90 days, their sales for ever.

#[path = "f013_common/mod.rs"]
mod f013_common;
mod f015_photos;

use std::sync::Arc;

use app::models::{ReceiptPhoto, Sale};
use app::services::Clock;
use app::support::fake::ManualClock;
use app::support::now_ms;
use f013_common::f010::{Kit, PHONE_TOKEN};
use f013_common::{hour, opening, outcomes};
use f015_photos::*;
use laravel::storage;
use laravel::testing::prelude::*;

/// Two sales of now, each with its photo stored.
async fn two_with_photos(app: &Application) -> (Kit, [Sale; 2]) {
    let (kit, ana, from) = hour(app).await;
    let mut second = read_from(&kit, &kit.pos.gcash, &photo(2));
    second["reference"]["number"] = "0012345678902".into();
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        sale_record(&kit, &ana, from, &photo(1)),
        ana.record(3, "sale", from + 120_000, second),
    ];
    assert_eq!(outcomes(app, &sent).await, ["stored"; 3]);
    for (seq, shade) in [(2, 1), (3, 2)] {
        let response = deliver(app, PHONE_TOKEN, seq, &photo(shade)).await;
        response.assert_status(201);
    }
    let sales = Sale::query().order_by(Sale::ts_ms).get().await.unwrap();
    (kit, sales.try_into().unwrap())
}

/// The daily task as it runs `days` after now.
async fn days_later(app: &Application, days: i64) {
    app.travel(days.days());
    app.swap_as(Arc::new(ManualClock::new(now_ms())) as Arc<dyn Clock>);
    app.tick("retention").await.unwrap();
}

async fn photo_of(sale: &Sale) -> ReceiptPhoto {
    let of_sale = ReceiptPhoto::query().filter(ReceiptPhoto::sale_id.eq(sale.id));
    of_sale.first_or_fail().await.unwrap()
}

#[laravel::test]
async fn f015_as8_10_a_photo_is_gone_on_day_91_and_its_sale_stays(app: Application) {
    let disk = storage::fake("receipts").unwrap();
    let (kit, [sale, _]) = two_with_photos(&app).await;
    let path = photo_of(&sale).await.path;
    days_later(&app, 89).await;
    disk.assert_exists(&path).await;
    assert_eq!(photo_of(&sale).await.erased_ms, None);

    days_later(&app, 2).await;
    disk.assert_missing(&path).await;
    assert_eq!(photo_of(&sale).await.erased_ms, Some(now_ms()));
    let owner = &kit.pos.owner;
    let response = app.get(address(&sale)).acting_as(owner).await;
    response.assert_status(404);

    let kept = Sale::find_or_fail(sale.id).await.unwrap();
    assert_eq!(kept.payment_ref.as_deref(), Some(NUMBER));
    assert_eq!(kept.photo_sha256, Some(sha(&photo(1))));
    app.get(format!("/shifts/{}", sale.shift_id.unwrap()))
        .acting_as(owner)
        .await
        .assert_inertia()
        .equals("sales.0.payments.0.photo", "erased")
        .equals("sales.1.payments.0.photo", "erased");
}

/// The server may have been off when the task should have run.
#[laravel::test]
async fn f015_a_photo_is_not_shown_from_day_90(app: Application) {
    let disk = storage::fake("receipts").unwrap();
    let (kit, [sale, _]) = two_with_photos(&app).await;
    app.travel(90.days());
    disk.assert_exists(&photo_of(&sale).await.path).await;
    let response = app.get(address(&sale)).acting_as(&kit.pos.owner).await;
    response.assert_status(404);
    app.get(format!("/shifts/{}", sale.shift_id.unwrap()))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
        .equals("sales.0.payments.0.photo", "erased");
}

#[laravel::test]
async fn f015_a_missing_file_does_not_stop_the_task(app: Application) {
    let disk = storage::fake("receipts").unwrap();
    let (_, [first, second]) = two_with_photos(&app).await;
    let paths = [photo_of(&first).await.path, photo_of(&second).await.path];
    disk.delete(&paths[0]).await.unwrap();
    days_later(&app, 91).await;
    disk.assert_missing(&paths[1]).await;
    for sale in [&first, &second] {
        assert!(photo_of(sale).await.erased_ms.is_some());
    }
}

/// Run every day, it has nothing to do for photos it erased before.
#[laravel::test]
async fn f015_a_photo_is_erased_once(app: Application) {
    let _disk = storage::fake("receipts").unwrap();
    let (_, [sale, _]) = two_with_photos(&app).await;
    days_later(&app, 91).await;
    let erased = photo_of(&sale).await.erased_ms;
    days_later(&app, 1).await;
    assert_eq!(photo_of(&sale).await.erased_ms, erased);
}

/// What goes wrong with the meters' readings does not keep photos for longer.
#[laravel::test]
async fn f015_sc009_photos_are_erased_when_the_readings_task_fails(app: Application) {
    let disk = storage::fake("receipts").unwrap();
    let (_, [sale, _]) = two_with_photos(&app).await;
    let path = photo_of(&sale).await.path;
    app.travel(91.days());
    app.swap_as(Arc::new(ManualClock::new(now_ms())) as Arc<dyn Clock>);
    laravel::db::query!("ALTER TABLE readings RENAME TO readings_away")
        .statement()
        .await
        .unwrap();
    assert!(app.tick("retention").await.is_err());
    disk.assert_missing(&path).await;
}
