//! 014 FR-032 with 015's photos: the picture of a later payment's receipt, shown to the owner and
//! kept for 90 days from when the money was taken.

use crate::f014_common;

use std::sync::Arc;

use app::actions::sale_payments::{NewPayment, NewPhoto};
use app::models::{LaterPayment, Receipt, ReceiptPhoto};
use app::services::Clock;
use app::services::receipt_photos;
use app::support::fake::ManualClock;
use f014_common::money::by_reference;
use f014_common::*;
use laravel::storage;
use laravel::testing::prelude::*;
use sha2::{Digest, Sha256};

const DAY: i64 = 24 * 60 * MIN;
const PICTURE: &str = "a picture";

fn hash() -> String {
    let digest = Sha256::digest(PICTURE);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// A wash sold on one day and paid by GCash five days later, its photo stored.
async fn paid_with_a_photo(f: &Floor<'_>) -> LaterPayment {
    let shift = f.opens(&f.p.ana).await;
    let order = f.sold_later_by(&f.p.ana, &shift, 1).await;
    f.wait(5 * DAY);
    let mut gcash = by_reference(f.p.gcash.id, "0012345678901");
    if let NewPayment::Method { photo, .. } = &mut gcash {
        *photo = Some(NewPhoto {
            sha256: hash(),
            amount_minor: Some(6_000),
            receipt: None,
        });
    }
    let payment = f.takes(&f.p.ana, &shift, &order, gcash).await.unwrap();
    receipt_photos::keep(&Receipt::from(&payment), PICTURE.into(), None, f.now())
        .await
        .unwrap();
    payment
}

fn address(payment: &LaterPayment) -> String {
    format!("/payments/{}/photo", payment.id)
}

#[laravel::test]
async fn f014_as8_8_the_owner_sees_the_photo_of_a_later_payment(app: Application) {
    let _disk = storage::fake("receipts").unwrap();
    let f = floor(&app).await;
    let payment = paid_with_a_photo(&f).await;
    let get = || app.get(address(&payment));
    get().acting_as(&f.p.owner).await.assert_ok();
    get().acting_as(&f.p.ben).await.assert_status(403);
    let sale = format!("/sales/{}/photo", payment.sale_id);
    let of_the_sale = app.get(sale).acting_as(&f.p.owner).await;
    of_the_sale.assert_status(404);
}

#[laravel::test]
async fn f014_fr032_a_payments_photo_is_kept_from_when_the_money_was_taken(app: Application) {
    let disk = storage::fake("receipts").unwrap();
    let f = floor(&app).await;
    let payment = paid_with_a_photo(&f).await;
    let stored = ReceiptPhoto::query().first_or_fail().await.unwrap();
    let after = async |days: i64| {
        let now = payment.ts_ms + days * DAY;
        app.swap_as(Arc::new(ManualClock::new(now)) as Arc<dyn Clock>);
        app.tick("retention").await.unwrap();
    };
    after(89).await;
    disk.assert_exists(&stored.path).await;
    after(91).await;
    disk.assert_missing(&stored.path).await;
    let kept = LaterPayment::find_or_fail(payment.id).await.unwrap();
    assert_eq!(kept.photo_sha256, Some(hash()));
    let gone = app.get(address(&payment)).acting_as(&f.p.owner).await;
    gone.assert_status(404);
}
