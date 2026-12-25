//! 021 US2 over `POST /service-photos`: the file of a photo arrives after its sale, is checked
//! against it, and is kept in two sizes.

mod f021_common;

use app::models::ServicePhotoFile;
use app::services::AuditGate;
use f021_common::f018::f014::f010::PHONE_TOKEN;
use f021_common::f018::f014::f010::f003::count;
use f021_common::f018::f014::f010::f003::ledger::run;
use f021_common::f018::f014::f013::{SECOND_TOKEN, second_tablet};
use f021_common::f018::f014::*;
use f021_common::photos::{file, light_photo, noise};
use f021_common::shoes::{deliver, shoes, sold};
use f021_common::with_photos;
use image::ImageFormat;
use laravel::storage::{self, Disk};
use laravel::stream::TryStreamExt;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use serde_json::Value;

async fn code(request: TestRequest, status: u16) -> String {
    let response = request.await;
    response.assert_status(status);
    let body: Value = response.json();
    body["code"].as_str().unwrap_or_default().to_owned()
}

async fn nothing_kept(disk: &Disk) {
    assert_eq!(count("service_photo_files").await, 0);
    let files: Vec<String> = disk.all_files("").try_collect().await.unwrap();
    assert_eq!(files, Vec::<String>::new());
}

#[laravel::test]
async fn f021_as2_7_a_photo_comes_days_after_its_sale(app: Application) {
    let disk = storage::fake("service-photos").unwrap();
    let photo = light_photo(1600, 900);
    let (_, photos) = sold(&app, &[&[&photo]]).await;
    app.travel(5.days());
    deliver(&app, PHONE_TOKEN, 2, &photo)
        .await
        .assert_status(201);

    disk.assert_contents(&photos[0].path(), &photo).await;
    let small = disk.get(&photos[0].small_path()).await.unwrap();
    let size = image::load_from_memory(&small).unwrap();
    assert_eq!((size.width(), size.height()), (192, 108));
    let kept = ServicePhotoFile::find_or_fail(photos[0].id).await.unwrap();
    assert_eq!(kept.bytes, photo.len() as i64);
    assert_eq!(kept.small_bytes, small.len() as i64);
    assert_eq!(kept.shop_id, photos[0].shop_id);
    assert!(kept.arrived_ms > photos[0].taken_ms);
    assert_eq!(kept.erased_ms, None);
}

#[laravel::test]
async fn f021_as2_7_a_photo_sent_again_is_already_there(app: Application) {
    let _disk = storage::fake("service-photos").unwrap();
    let photo = light_photo(40, 30);
    sold(&app, &[&[&photo]]).await;
    for status in [201, 200] {
        deliver(&app, PHONE_TOKEN, 2, &photo)
            .await
            .assert_status(status);
    }
    assert_eq!(count("service_photo_files").await, 1);
}

#[laravel::test]
async fn f021_as2_5_the_same_picture_on_two_lines_is_sent_once(app: Application) {
    let disk = storage::fake("service-photos").unwrap();
    let (both, other) = (light_photo(40, 30), light_photo(30, 40));
    let (_, photos) = sold(&app, &[&[&both], &[&other, &both]]).await;
    deliver(&app, PHONE_TOKEN, 2, &both)
        .await
        .assert_status(201);
    let named = f021_common::fingerprint(&both);
    for photo in &photos {
        let here = disk.exists(&photo.path()).await.unwrap();
        assert_eq!(here, photo.sha256 == named);
    }
    assert_eq!(count("service_photo_files").await, 2);
}

#[laravel::test]
async fn f021_fr009_a_photo_needs_a_sale_of_that_tablet(app: Application) {
    let disk = storage::fake("service-photos").unwrap();
    let photo = light_photo(40, 30);
    let (f, _) = sold(&app, &[&[&photo]]).await;
    second_tablet(&f.kit).await;
    let unknown = deliver(&app, PHONE_TOKEN, 9, &photo);
    assert_eq!(code(unknown, 404).await, "sale_unknown");
    let of_another = deliver(&app, SECOND_TOKEN, 2, &photo);
    assert_eq!(code(of_another, 404).await, "sale_unknown");
    deliver(&app, "not-a-tablet", 2, &photo)
        .await
        .assert_status(401);
    nothing_kept(&disk).await;
}

#[laravel::test]
async fn f021_fr009_a_photo_waits_for_its_held_sale(app: Application) {
    let _disk = storage::fake("service-photos").unwrap();
    let f = shoes(&app).await;
    let photo = light_photo(40, 30);
    // A name is missing, so both are held.
    let line = with_photos(f.shoes("required", "required"), &[(&photo, 1_000)]);
    let sent = [2, 3].map(|seq| f.sale(seq, std::slice::from_ref(&line), None));
    assert_eq!(outcomes(&app, &sent).await, ["cannot_store"; 2]);
    let waiting = deliver(&app, PHONE_TOKEN, 2, &photo);
    assert_eq!(code(waiting, 404).await, "sale_unknown");

    f.decide(&app, 2, "accept").await;
    f.decide(&app, 3, "refuse").await;
    deliver(&app, PHONE_TOKEN, 2, &photo)
        .await
        .assert_status(201);
    let refused = deliver(&app, PHONE_TOKEN, 3, &photo);
    assert_eq!(code(refused, 410).await, "not_needed");
}

#[laravel::test]
async fn f021_fr016_another_photo_than_the_sales_is_refused(app: Application) {
    let disk = storage::fake("service-photos").unwrap();
    sold(&app, &[&[&light_photo(40, 30)]]).await;
    let other = deliver(&app, PHONE_TOKEN, 2, &light_photo(30, 40));
    assert_eq!(code(other, 409).await, "photo_differs");
    nothing_kept(&disk).await;
}

/// The sale names them, but no app of the shop makes such files.
#[laravel::test]
async fn f021_fr025_only_a_light_jpeg_is_kept(app: Application) {
    let disk = storage::fake("service-photos").unwrap();
    let png = file(noise(40, 30), ImageFormat::Png);
    let wide = light_photo(1601, 20);
    let heavy = file(noise(900, 900), ImageFormat::Jpeg);
    assert!(heavy.len() > 300 * 1024);
    let not_a_picture = b"not a picture".to_vec();
    let all: [&[u8]; 4] = [&png, &wide, &heavy, &not_a_picture];
    sold(&app, &[&all]).await;
    for photo in all {
        let request = deliver(&app, PHONE_TOKEN, 2, photo);
        assert_eq!(code(request, 409).await, "photo_differs");
    }
    nothing_kept(&disk).await;
}

#[laravel::test]
async fn f021_fr018_a_photo_whose_time_is_over_is_not_needed(app: Application) {
    let disk = storage::fake("service-photos").unwrap();
    let photo = light_photo(40, 30);
    sold(&app, &[&[&photo]]).await;
    app.travel(31.days());
    let late = deliver(&app, PHONE_TOKEN, 2, &photo);
    assert_eq!(code(late, 410).await, "not_needed");
    nothing_kept(&disk).await;
}

/// A removed tablet, with nobody signed in, still hands over what it holds. No money is in a photo,
/// so the check of the history does not stop it.
#[laravel::test]
async fn f021_fr009_a_removed_tablet_delivers_its_photos(app: Application) {
    let _disk = storage::fake("service-photos").unwrap();
    let photo = light_photo(40, 30);
    let (f, _) = sold(&app, &[&[&photo]]).await;
    let now = app::support::now_ms();
    app::actions::phones::revoke(f.kit.pos.owner.id, &f.kit.phone, now)
        .await
        .unwrap();
    app.swap(AuditGate::new(false));
    deliver(&app, PHONE_TOKEN, 2, &photo)
        .await
        .assert_status(201);
}

#[laravel::test]
async fn f021_fr016_nothing_is_left_on_the_disk_when_saving_fails(app: Application) {
    let disk = storage::fake("service-photos").unwrap();
    let photo = light_photo(40, 30);
    sold(&app, &[&[&photo]]).await;
    let full = "CREATE TRIGGER full BEFORE INSERT ON service_photo_files
                BEGIN SELECT RAISE(ABORT, 'full'); END";
    run(full).await.unwrap();
    deliver(&app, PHONE_TOKEN, 2, &photo)
        .await
        .assert_status(500);
    nothing_kept(&disk).await;

    run("DROP TRIGGER full").await.unwrap();
    deliver(&app, PHONE_TOKEN, 2, &photo)
        .await
        .assert_status(201);
}
