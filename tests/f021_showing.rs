//! 021 US5: the owner looks back at the photos of a sale, and sees what became of each.

use crate::f021_common;

use app::actions::phones;
use app::models::{Order, Sale, ServicePhoto};
use app::support::now_ms;
use f021_common::f018::f014::f010::PHONE_TOKEN;
use f021_common::f018::f014::f010::f003::last_sale;
use f021_common::f018::f014::*;
use f021_common::photos::light_photo;
use f021_common::shoes::{Shoes, deliver, shoes, sold};
use f021_common::{fingerprint, with_photos, with_photos_of};
use laravel::inertia::AssertablePage;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn opened(app: &Application, f: &Shoes, path: &str) -> AssertablePage {
    app.get(path)
        .acting_as(&f.kit.pos.owner)
        .await
        .assert_inertia()
}

async fn order_page(app: &Application, f: &Shoes, sale: &Sale) -> AssertablePage {
    let order = Order::query().filter(Order::sale_id.eq(sale.id));
    let order = order.first_or_fail().await.unwrap();
    opened(app, f, &format!("/orders/{}", order.id)).await
}

async fn shift_page(app: &Application, f: &Shoes, sale: &Sale) -> AssertablePage {
    opened(app, f, &format!("/shifts/{}", sale.shift_id.unwrap())).await
}

fn address(photo: &ServicePhoto) -> String {
    format!("/photos/{}", photo.id)
}

/// Record 2: a wash, so that it makes an order, and one Shoe cleaning with `photo`.
async fn washed(app: &Application, photo: &[u8]) -> (Shoes, Sale, ServicePhoto) {
    let f = shoes(app).await;
    let mut sale = laundry(&f.kit, 1, 1, 1, 0);
    let line = with_photos(f.shoes("required", "no"), &[(photo, 1_000)]);
    sale["lines"].as_array_mut().unwrap().push(line);
    let record = f.ana.record(2, "sale", f.from + 2 * MINUTE, sale);
    assert_eq!(outcomes(app, &[record]).await, ["stored"]);
    let sale = last_sale().await;
    let mut photos = ServicePhoto::of_sales([sale.id]).await.unwrap();
    (f, sale, photos.remove(0))
}

/// What the page of its order says of the photo of [`washed`].
async fn state(app: &Application, f: &Shoes, sale: &Sale) -> Value {
    let page = order_page(app, f, sale).await;
    let sale = page.prop("sale").unwrap();
    sale["lines"][1]["photos"][0]["state"].clone()
}

#[laravel::test]
async fn f021_as5_1_each_photo_is_with_its_line_and_its_time(app: Application) {
    let _disk = storage::fake("service-photos").unwrap();
    let [left, right, other, pair] =
        [(40, 30), (30, 40), (20, 30), (50, 30)].map(|(w, h)| light_photo(w, h));
    let f = shoes(&app).await;
    let mut two_pairs = f.shoes("required", "no");
    two_pairs["quantity"] = json!(2);
    let two = [(left.as_slice(), 60_000), (right.as_slice(), 1_000)];
    let mut package = f.pair("optional", "no");
    package["parts"][0] = with_photos(package["parts"][0].take(), &[(&pair, 5_000)]);
    let mut sale = laundry(&f.kit, 1, 1, 1, 0);
    let lines = sale["lines"].as_array_mut().unwrap();
    let two_pairs = with_photos(two_pairs, &two);
    lines.extend([with_photos_of(two_pairs, 2, &[(&other, 500)]), package]);
    let mut record = f.ana.record(2, "sale", f.from + 2 * MINUTE, sale);
    record["time_certain"] = json!(false);
    assert_eq!(outcomes(&app, &[record]).await, ["stored"]);

    let sale = last_sale().await;
    let photos = ServicePhoto::of_sales([sale.id]).await.unwrap();
    let shown = |file: &[u8], piece: i64, before_ms: i64| {
        let photo = photos.iter().find(|p| p.sha256 == fingerprint(file));
        json!({
            "id": photo.unwrap().id,
            "piece": piece,
            "taken_ms": sale.ts_ms - before_ms,
            "time_certain": false,
            "state": "waiting",
            "erased_ms": null,
            "with_change": false,
            "sha256": fingerprint(file),
        })
    };
    let order = order_page(&app, &f, &sale).await;
    let shift = shift_page(&app, &f, &sale).await;
    for shown_sale in [
        order.prop("sale").unwrap().clone(),
        shift.prop("sales").unwrap()[0].clone(),
    ] {
        assert_eq!(shown_sale["time_certain"], false);
        let lines = &shown_sale["lines"];
        assert_eq!(lines[0]["photos"], json!([]));
        let of_shoes = json!([
            shown(&left, 1, 60_000),
            shown(&right, 1, 1_000),
            shown(&other, 2, 500)
        ]);
        assert_eq!(lines[1]["photos"], of_shoes);
        assert_eq!(lines[2]["photos"], json!([]));
        let parts = &lines[2]["parts"];
        assert_eq!(parts[0]["photos"], json!([shown(&pair, 1, 5_000)]));
        assert_eq!(parts[1]["photos"], json!([]));
    }
}

#[laravel::test]
async fn f021_as5_2_no_address_changes_or_removes_a_photo(app: Application) {
    let mut ways: Vec<(String, Vec<String>)> = app
        .routes()
        .iter()
        .filter(|route| route.uri.contains("{service_photo}"))
        .map(|route| (route.uri.clone(), route.methods.clone()))
        .collect();
    ways.retain(|(uri, _)| !uri.starts_with("/api"));
    assert_eq!(ways.len(), 2, "{ways:?}");
    for (uri, methods) in ways {
        assert!(
            methods.iter().all(|m| m == "GET" || m == "HEAD"),
            "{uri}: {methods:?}"
        );
    }
}

/// The page of an opened sale reads every file. A list does not, and says it when the photo is opened.
#[laravel::test]
async fn f021_as5_2_a_file_that_was_changed_says_so(app: Application) {
    let disk = storage::fake("service-photos").unwrap();
    let mut picture = light_photo(40, 30);
    let (f, sale, photo) = washed(&app, &picture).await;
    deliver(&app, PHONE_TOKEN, 2, &picture)
        .await
        .assert_status(201);
    let look = || app.get(address(&photo)).acting_as(&f.kit.pos.owner);
    assert_eq!(state(&app, &f, &sale).await, "here");
    look().await.assert_header("x-photo-state", "here");

    let last = picture.len() - 1;
    picture[last] ^= 1;
    disk.put(&photo.path(), picture).await.unwrap();
    assert_eq!(state(&app, &f, &sale).await, "changed");
    look().await.assert_header("x-photo-state", "changed");
    let list = shift_page(&app, &f, &sale).await;
    list.equals("sales.0.lines.1.photos.0.state", "here");
}

#[laravel::test]
async fn f021_as5_3_a_photo_waits_on_the_tablet_until_it_arrives(app: Application) {
    let disk = storage::fake("service-photos").unwrap();
    let picture = light_photo(40, 30);
    let (f, sale, photo) = washed(&app, &picture).await;
    assert_eq!(state(&app, &f, &sale).await, "waiting");
    phones::revoke(f.kit.pos.owner.id, &f.kit.phone, now_ms())
        .await
        .unwrap();
    assert_eq!(state(&app, &f, &sale).await, "never");

    deliver(&app, PHONE_TOKEN, 2, &picture)
        .await
        .assert_status(201);
    assert_eq!(state(&app, &f, &sale).await, "here");

    disk.delete(&photo.path()).await.unwrap();
    assert_eq!(state(&app, &f, &sale).await, "missing");
    let list = shift_page(&app, &f, &sale).await;
    list.equals("sales.0.lines.1.photos.0.state", "missing");
    app.get(address(&photo))
        .acting_as(&f.kit.pos.owner)
        .await
        .assert_status(404);
}

#[laravel::test]
async fn f021_fr017_only_the_owner_opens_a_photo_and_nothing_stores_it(app: Application) {
    let disk = storage::fake("service-photos").unwrap();
    let picture = light_photo(400, 300);
    let (f, photos) = sold(&app, &[&[&picture]]).await;
    let photo = &photos[0];
    let both = [address(photo), format!("{}/small", address(photo))];
    for address in &both {
        let owner = &f.kit.pos.owner;
        let early = app.get(address).acting_as(owner).await;
        early.assert_status(404);
    }
    deliver(&app, PHONE_TOKEN, 2, &picture)
        .await
        .assert_status(201);

    let small = disk.get(&photo.small_path()).await.unwrap().to_vec();
    for (address, file) in both.iter().zip([picture, small]) {
        let shown = app.get(address).acting_as(&f.kit.pos.owner).await;
        shown.assert_ok();
        shown.assert_header("content-type", "image/jpeg");
        shown.assert_header("cache-control", "no-store");
        assert_eq!(shown.text(), String::from_utf8_lossy(&file));

        let of_ana = app.get(address).acting_as(&f.kit.pos.ana).await;
        of_ana.assert_status(404);
        app.get(address).await.assert_redirect();
    }
}
