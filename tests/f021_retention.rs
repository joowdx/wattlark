//! 021 FR-018: the name and the photos of every sale are erased after 30 days: with an order as in 014,
//! and without one 30 days after the sale, or after its void.

mod f014_common;
#[path = "f021_common/photos.rs"]
mod photos;

use app::actions::{Made, void_requests};
use app::models::{
    ItemKind, LineSpec, Order, PhotoChange, Sale, SaleLine, SaleName, ServicePhoto,
    ServicePhotoChange, ServicePhotoFile, Shift,
};
use app::services::{photo_drafts, service_photos};
use f014_common::*;
use laravel::model::create;
use laravel::storage::{self, Disk};
use laravel::stream::TryStreamExt;
use laravel::testing::prelude::*;
use photos::light_photo;

const DAY: i64 = 24 * 60 * MIN;
const NAME: &str = "Mrs. Reyes";

async fn days_later(f: &Floor<'_>, days: i64) {
    f.wait(days * DAY);
    f.app.tick("retention").await.unwrap();
}

async fn named(sale: &Sale) -> bool {
    SaleName::find(sale.id).await.unwrap().is_some()
}

/// A sale of the service Detergent, which makes no order, with a name.
async fn service(f: &Floor<'_>) -> Sale {
    let (item, now) = (f.p.detergent.clone(), f.now());
    assert_eq!(item.kind, ItemKind::Service);
    let line = LineSpec {
        item_id: item.id,
        item_name: item.name,
        item_kind: item.kind,
        quantity: 1,
        unit_price_minor: 1_500,
    };
    let shift = match Shift::query().first().await.unwrap() {
        Some(open) => open,
        None => {
            let shift = Shift::factory().recycle(&f.p.shop).recycle(&f.p.owner);
            shift.create().await.unwrap()
        }
    };
    let sale = Sale::factory()
        .recycle(&shift)
        .recycle(&f.p.shop)
        .recycle(&f.p.owner)
        .state(move |s, _| s.ts_ms(now).arrived_ms(now))
        .lines(vec![line])
        .create()
        .await
        .unwrap();
    create!(SaleName {
        sale_id: sale.id,
        shop_id: sale.shop_id,
        name: NAME.to_owned(),
        ts_ms: now,
    })
    .await
    .unwrap();
    sale
}

async fn voided(f: &Floor<'_>, sale: &Sale) {
    void_requests::request(&f.p.owner, sale, "Wrong", None, &Made::at(f.now()))
        .await
        .unwrap();
}

#[laravel::test]
async fn f021_fr018_without_an_order_the_name_goes_30_days_after_the_sale(app: Application) {
    let f = floor(&app).await;
    let sale = service(&f).await;
    days_later(&f, 29).await;
    assert!(named(&sale).await);
    days_later(&f, 2).await;
    assert!(!named(&sale).await);
}

#[laravel::test]
async fn f021_fr018_a_voided_sale_keeps_its_name_30_days_after_the_void(app: Application) {
    let f = floor(&app).await;
    let sale = service(&f).await;
    f.wait(10 * DAY);
    voided(&f, &sale).await;
    days_later(&f, 29).await;
    assert!(named(&sale).await);
    days_later(&f, 2).await;
    assert!(!named(&sale).await);
}

#[laravel::test]
async fn f021_fr018_an_order_keeps_its_name_until_it_is_released_and_30_days_more(
    app: Application,
) {
    let f = floor(&app).await;
    let released: Order = f.sell(1, 0, Some(NAME)).await;
    let never_collected = f.sell(1, 0, Some(NAME)).await;
    let gone = f.sell(1, 0, Some(NAME)).await;
    let (first, second) = (f.sale(&released).await, f.sale(&never_collected).await);
    let third = f.sale(&gone).await;
    days_later(&f, 40).await;
    f.marked(&released, &[because(step("released"), "In a hurry")])
        .await;
    voided(&f, &third).await;

    days_later(&f, 29).await;
    assert!(named(&first).await && named(&second).await && named(&third).await);
    days_later(&f, 2).await;
    assert!(!named(&first).await && !named(&third).await);
    assert!(named(&second).await, "it waits in the shop");
}

#[laravel::test]
async fn f021_fr018_an_order_voided_after_its_release_keeps_its_name_30_days_after_the_void(
    app: Application,
) {
    let f = floor(&app).await;
    let order = f.sell(1, 0, Some(NAME)).await;
    let sale = f.sale(&order).await;
    f.marked(&order, &[because(step("released"), "In a hurry")])
        .await;
    f.wait(20 * DAY);
    voided(&f, &sale).await;
    days_later(&f, 29).await;
    assert!(named(&sale).await);
    days_later(&f, 2).await;
    assert!(!named(&sale).await);
}

/// A photo of the first line of `sale`, and its two files.
async fn photographed(sale: &Sale, now_ms: i64) -> ServicePhoto {
    let line = SaleLine::query().filter(SaleLine::sale_id.eq(sale.id));
    let picture = light_photo(40, 30);
    let photo = create!(ServicePhoto {
        shop_id: sale.shop_id,
        sale_id: sale.id,
        sale_line_id: line.first_or_fail().await.unwrap().id,
        piece: 1,
        position: 1,
        sha256: app::support::sha256_hex(&picture),
        taken_ms: sale.ts_ms,
    })
    .await
    .unwrap();
    let files = (picture.clone().into(), picture.into());
    let of_sale = std::slice::from_ref(&photo);
    service_photos::keep(of_sale, files.0, files.1, now_ms)
        .await
        .unwrap();
    photo
}

/// When its files were erased, and that they are there until then.
async fn erased_ms(disk: &Disk, photo: &ServicePhoto) -> Option<i64> {
    let file = ServicePhotoFile::find_or_fail(photo.id).await.unwrap();
    for path in [photo.path(), photo.small_path()] {
        let here = disk.exists(&path).await.unwrap();
        assert_eq!(here, file.erased_ms.is_none(), "{path}");
    }
    file.erased_ms
}

#[laravel::test]
async fn f021_as5_4_photos_go_30_days_after_the_order_was_released_and_paid(app: Application) {
    let disk = storage::fake("service-photos").unwrap();
    let f = floor(&app).await;
    let order = f.sell(1, 0, None).await;
    let photo = photographed(&f.sale(&order).await, f.now()).await;
    days_later(&f, 40).await;
    assert_eq!(erased_ms(&disk, &photo).await, None, "not collected");

    f.marked(&order, &[because(step("released"), "In a hurry")])
        .await;
    days_later(&f, 29).await;
    assert_eq!(erased_ms(&disk, &photo).await, None);
    days_later(&f, 2).await;
    assert_eq!(erased_ms(&disk, &photo).await, Some(f.now()));

    let page = f.owner_opens(&format!("/orders/{}", order.id)).await;
    page.has_count("sale.lines.0.photos", 1)
        .equals("sale.lines.0.photos.0.state", "erased")
        .equals("sale.lines.0.photos.0.erased_ms", f.now());
}

#[laravel::test]
async fn f021_sc007_without_an_order_photos_go_30_days_after_the_sale_or_its_void(
    app: Application,
) {
    let disk = storage::fake("service-photos").unwrap();
    let f = floor(&app).await;
    let (first, second) = (service(&f).await, service(&f).await);
    let kept = photographed(&first, f.now()).await;
    let gone = photographed(&second, f.now()).await;
    f.wait(10 * DAY);
    voided(&f, &second).await;
    days_later(&f, 19).await;
    assert_eq!(erased_ms(&disk, &kept).await, None);
    days_later(&f, 2).await;
    assert!(erased_ms(&disk, &kept).await.is_some());
    assert_eq!(erased_ms(&disk, &gone).await, None, "10 days later");
    days_later(&f, 10).await;
    assert!(erased_ms(&disk, &gone).await.is_some());
}

/// The time of an erased photo stays the day it was erased.
#[laravel::test]
async fn f021_sc007_a_file_that_cannot_be_erased_is_tried_the_next_day(app: Application) {
    let disk = storage::fake("service-photos").unwrap();
    let f = floor(&app).await;
    let stuck = photographed(&service(&f).await, f.now()).await;
    let other = photographed(&service(&f).await, f.now()).await;
    // A folder with something in it stands where the file should be.
    let inside = format!("{}/inside", stuck.path());
    disk.delete(&stuck.path()).await.unwrap();
    disk.put(&inside, "x").await.unwrap();
    days_later(&f, 31).await;
    let row = ServicePhotoFile::find_or_fail(stuck.id).await.unwrap();
    assert_eq!(row.erased_ms, None);
    let first_day = erased_ms(&disk, &other).await;
    assert_eq!(first_day, Some(f.now()));

    disk.delete(&inside).await.unwrap();
    disk.delete_directory(&stuck.path()).await.unwrap();
    days_later(&f, 1).await;
    assert_eq!(erased_ms(&disk, &stuck).await, Some(f.now()));
    assert_eq!(erased_ms(&disk, &other).await, first_day);
}

/// The photo that a change took away goes with the rest, and the page still says that it was there.
#[laravel::test]
async fn f021_as5_4_a_replaced_photo_is_erased_with_the_others(app: Application) {
    let disk = storage::fake("service-photos").unwrap();
    let f = floor(&app).await;
    let order = f.sell(1, 0, None).await;
    let sale = f.sale(&order).await;
    let old = photographed(&sale, f.now()).await;
    let change = create!(ServicePhotoChange {
        shop_id: sale.shop_id,
        order_id: order.id,
        sale_id: sale.id,
        sale_line_id: old.sale_line_id,
        piece: 1,
        change: PhotoChange::Removed,
        removed_photo_id: Some(old.id),
        user_id: f.p.owner.id,
        ts_ms: f.now(),
        arrived_ms: f.now(),
        time_certain: true,
        submit_key: "a".repeat(32),
    });
    change.await.unwrap();
    f.marked(&order, &[because(step("released"), "In a hurry")])
        .await;
    days_later(&f, 29).await;
    assert_eq!(erased_ms(&disk, &old).await, None);
    days_later(&f, 2).await;
    assert_eq!(erased_ms(&disk, &old).await, Some(f.now()));

    let page = f.owner_opens(&format!("/orders/{}", order.id)).await;
    page.has_count("sale.lines.0.photos", 0)
        .equals("sale.photo_changes.0.change", "removed")
        .equals("sale.photo_changes.0.photo.state", "erased");
}

#[laravel::test]
async fn f021_sc007_the_folder_of_a_shop_goes_with_its_last_photo(app: Application) {
    let disk = storage::fake("service-photos").unwrap();
    let f = floor(&app).await;
    let first = photographed(&service(&f).await, f.now()).await;
    disk.put("another-shop/photo.jpg", "x").await.unwrap();
    f.wait(10 * DAY);
    let second = photographed(&service(&f).await, f.now()).await;
    let folders = async || {
        let folders = disk.directories("");
        let mut folders: Vec<String> = folders.try_collect().await.unwrap();
        folders.sort();
        folders
    };
    days_later(&f, 21).await;
    assert!(erased_ms(&disk, &first).await.is_some());
    assert_eq!(folders().await.len(), 2);
    days_later(&f, 10).await;
    assert!(erased_ms(&disk, &second).await.is_some());
    assert_eq!(folders().await, ["another-shop"]);
}

#[laravel::test]
async fn f021_fr018_a_photo_that_no_sale_took_goes_after_a_day(app: Application) {
    let disk = storage::fake("service-photos").unwrap();
    let f = floor(&app).await;
    let shop = f.p.shop.id;
    let sha256 = photo_drafts::keep(shop, light_photo(40, 30).into()).await;
    let sha256 = sha256.unwrap();
    let hours_later = async |hours: i64| {
        f.wait(hours * 60 * MIN);
        f.app.tick("retention").await.unwrap();
        photo_drafts::find(shop, &sha256).await.unwrap().is_some()
    };
    assert!(hours_later(23).await);
    assert!(!hours_later(2).await);
    let files: Vec<String> = disk.all_files("").try_collect().await.unwrap();
    assert!(files.is_empty(), "{files:?}");
}
