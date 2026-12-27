//! 021 US4 in the app's answers (contracts/attendant-api.md): what of an order is tracked, its photos
//! and their files, for every attendant of the shop.

use crate::f021_common;

use app::actions::phones;
use app::models::{Asks, IDLE_LIMIT_MS, Phone, PhoneSession, ServicePhoto};
use app::services::{QueueNews, service_photos};
use app::support::now_ms;
use f021_common::f018::f014::f010::f003::last_sale;
use f021_common::f018::f014::f010::{PHONE_TOKEN, api_get};
use f021_common::f018::f014::f013::{SECOND_TOKEN, second_tablet, sign_in_on};
use f021_common::f018::f014::*;
use f021_common::f018::{holds, line};
use f021_common::photos::light_photo;
use f021_common::shoes::{Shoes, deliver, shoes};
use f021_common::{asking, fingerprint, with_photos};
use laravel::model::update;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Record 2, order 1: a tracked Shoe cleaning with `photo`, and a Fresh pair with nothing tracked.
async fn tracked(app: &Application, photo: &[u8]) -> (Shoes, ServicePhoto) {
    let f = shoes(app).await;
    let cleaning = line(&f.sells.shoes, 1, 25_000, &[]);
    let cleaning = asking(cleaning, "required", "no", true);
    let mut sale = f.sale(
        2,
        &[
            with_photos(cleaning, &[(photo, 1_000)]),
            line(
                &f.sells.package,
                1,
                30_000,
                &[holds(&f.sells.shoes, 1), holds(&f.kit.pos.detergent, 1)],
            ),
        ],
        Some("Mrs. Reyes"),
    );
    sale["data"]["order_number"] = json!(1);
    assert_eq!(outcomes(app, &[sale]).await, ["stored"]);
    let photos = ServicePhoto::of_sales([last_sale().await.id]).await;
    (f, photos.unwrap().remove(0))
}

async fn read(app: &Application, path: &str, token: &str) -> Value {
    let response = api_get(app, path, token).await;
    response.assert_ok();
    response.json()
}

fn address(photo: &ServicePhoto) -> String {
    format!("/service-photos/{}", photo.id)
}

async fn arrives(app: &Application, photo: &[u8]) {
    deliver(app, PHONE_TOKEN, 2, photo).await.assert_status(201);
}

#[laravel::test]
async fn f021_as4_5_the_queue_says_what_is_tracked_and_its_photos(app: Application) {
    let _disk = storage::fake("service-photos").unwrap();
    let picture = light_photo(40, 30);
    let (f, photo) = tracked(&app, &picture).await;
    let token = &f.ana.token;
    let shown = |state: &str| json!([{ "id": photo.id, "piece": 1, "sha256": fingerprint(&picture), "state": state }]);
    let queue = read(&app, "/queue", token).await;
    let package = json!({ "line_no": 2, "item_id": f.sells.package.id, "quantity": 1 });
    assert_eq!(
        queue["orders"][0]["items"],
        json!([{
            "line": 1, "part": null, "item_id": f.sells.shoes.id, "kind": "service",
            "name": "Shoe cleaning", "variant": null, "quantity": 1, "package": null, "tracked": true,
            "queue_id": f.kit.pos.shop.id, "asks_photo": "required", "photos": shown("waiting"), "no_photo": null, "change_waiting": false,
        }, {
            "line": 2, "part": 1, "item_id": f.sells.shoes.id, "kind": "service",
            "name": "Shoe cleaning", "variant": null, "quantity": 1, "package": "Fresh pair", "package_line": package,
            "tracked": false, "queue_id": null, "asks_photo": "no", "photos": [], "no_photo": null, "change_waiting": false,
        }, {
            "line": 2, "part": 2, "item_id": f.kit.pos.detergent.id, "kind": "service",
            "name": "Detergent", "variant": null, "quantity": 1, "package": "Fresh pair", "package_line": package,
            "tracked": false, "queue_id": null, "asks_photo": "no", "photos": [], "no_photo": null, "change_waiting": false,
        }])
    );

    arrives(&app, &picture).await;
    let state = async |path: &str| {
        let body = read(&app, path, token).await;
        body["orders"][0]["items"][0]["photos"].clone()
    };
    assert_eq!(state("/queue").await, shown("here"));

    let steps = ["started", "finished", "released"].map(step);
    let marked = f
        .ana
        .record(3, "queue", f.from + 3 * MINUTE, marks(2, &steps));
    assert_eq!(outcomes(&app, &[marked]).await, ["stored"]);
    assert_eq!(state("/released-orders").await, shown("here"));
    let released = read(&app, "/released-orders", token).await;
    let entries = released["orders"][0]["entries"].as_array().unwrap();
    let names: Vec<_> = entries
        .iter()
        .map(|e| e["step"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["named", "started", "finished", "released"]);
    service_photos::erase(&photo, now_ms()).await.unwrap();
    assert_eq!(state("/released-orders").await, shown("erased"));
}

#[laravel::test]
async fn f021_as2_8_the_queue_says_why_a_required_photo_is_missing(app: Application) {
    let f = shoes(&app).await;
    let without = |sold: Value, why: &str| {
        let mut sold = asking(sold, "required", "no", true);
        sold["no_photo"] = json!(why);
        sold
    };
    let lines = [
        without(line(&f.sells.shoes, 1, 25_000, &[]), "camera"),
        line(
            &f.sells.package,
            1,
            30_000,
            &[
                without(holds(&f.sells.shoes, 1), "space"),
                holds(&f.kit.pos.detergent, 1),
            ],
        ),
    ];
    let mut sale = f.sale(2, &lines, None);
    sale["data"]["order_number"] = json!(1);
    assert_eq!(outcomes(&app, &[sale]).await, ["stored"]);
    let queue = read(&app, "/queue", &f.ana.token).await;
    let items = queue["orders"][0]["items"].as_array().unwrap();
    let why: Vec<_> = items.iter().map(|i| i["no_photo"].clone()).collect();
    assert_eq!(why, [json!("camera"), json!("space"), Value::Null]);
}

#[laravel::test]
async fn f021_as4_5_a_photo_that_cannot_be_shown_is_missing(app: Application) {
    let disk = storage::fake("service-photos").unwrap();
    let picture = light_photo(40, 30);
    let (f, photo) = tracked(&app, &picture).await;
    second_tablet(&f.kit).await;
    let ben = sign_in_on(&app, SECOND_TOKEN, "ben").await;
    let state = async || {
        let body = read(&app, "/queue", &ben.token).await;
        body["orders"][0]["items"][0]["photos"][0]["state"].clone()
    };
    phones::revoke(f.kit.pos.owner.id, &f.kit.phone, now_ms())
        .await
        .unwrap();
    assert_eq!(state().await, "missing", "never arrived");
    arrives(&app, &picture).await;
    assert_eq!(state().await, "here");
    disk.delete(&photo.path()).await.unwrap();
    assert_eq!(state().await, "missing");
}

#[laravel::test]
async fn f021_as4_5_every_attendant_of_the_shop_sees_both_sizes(app: Application) {
    let disk = storage::fake("service-photos").unwrap();
    let mut picture = light_photo(400, 300);
    let (f, photo) = tracked(&app, &picture).await;
    second_tablet(&f.kit).await;
    // Ben has no shift.
    let ben = sign_in_on(&app, SECOND_TOKEN, "ben").await;
    let both = [address(&photo), format!("{}/small", address(&photo))];
    let code = async |at: &str| api_get(&app, at, &ben.token).await.status().as_u16();
    for at in &both {
        assert_eq!(code(at).await, 404, "not arrived");
    }
    arrives(&app, &picture).await;
    let small = disk.get(&photo.small_path()).await.unwrap().to_vec();
    for (at, file) in both.iter().zip([picture.clone(), small]) {
        let shown = api_get(&app, at, &ben.token).await;
        shown.assert_ok();
        shown.assert_header("content-type", "image/jpeg");
        shown.assert_header("cache-control", "no-store");
        assert_eq!(shown.text(), String::from_utf8_lossy(&file));
        api_get(&app, at, "no-such-token").await.assert_status(401);
    }
    let last = picture.len() - 1;
    picture[last] ^= 1;
    disk.put(&photo.path(), picture).await.unwrap();
    assert_eq!(code(&both[0]).await, 404, "changed");
    service_photos::erase(&photo, now_ms()).await.unwrap();
    for at in &both {
        assert_eq!(code(at).await, 404, "erased");
    }
}

#[laravel::test]
async fn f021_as4_5_no_other_shop_sees_a_photo(app: Application) {
    let _disk = storage::fake("service-photos").unwrap();
    let picture = light_photo(40, 30);
    let (f, photo) = tracked(&app, &picture).await;
    arrives(&app, &picture).await;
    let elsewhere = &f.kit.pos.other_shop;
    Phone::factory()
        .recycle(elsewhere)
        .recycle(&f.kit.pos.owner)
        .token(SECOND_TOKEN)
        .create()
        .await
        .unwrap();
    let cora = sign_in_on(&app, SECOND_TOKEN, "cora").await;
    for at in [address(&photo), format!("{}/small", address(&photo))] {
        api_get(&app, &at, &cora.token).await.assert_status(404);
    }
}

#[laravel::test]
async fn f021_as4_5_looking_at_a_photo_does_not_count_as_use(app: Application) {
    let _disk = storage::fake("service-photos").unwrap();
    let picture = light_photo(40, 30);
    let (f, photo) = tracked(&app, &picture).await;
    arrives(&app, &picture).await;
    let nearly = now_ms() - IDLE_LIMIT_MS + 5 * MINUTE;
    update!(PhoneSession::query() {
        last_active_ms: nearly
    })
    .await
    .unwrap();
    for at in [address(&photo), format!("{}/small", address(&photo))] {
        api_get(&app, &at, &f.ana.token).await.assert_ok();
    }
    let session = PhoneSession::by_token(&f.ana.token).await.unwrap().unwrap();
    assert_eq!(session.last_active_ms, nearly);
}

#[laravel::test]
async fn f021_as4_5_an_arrival_and_an_erasing_are_news(app: Application) {
    let _disk = storage::fake("service-photos").unwrap();
    let picture = light_photo(40, 30);
    let (f, photo) = tracked(&app, &picture).await;
    let news = app.resolve::<QueueNews>().await;
    let shop = f.kit.pos.shop.id;
    let first = news.revision(shop);
    arrives(&app, &picture).await;
    assert_eq!(news.revision(shop), first + 1);
    deliver(&app, PHONE_TOKEN, 2, &picture)
        .await
        .assert_status(200);
    assert_eq!(news.revision(shop), first + 1, "it was here already");
    service_photos::erase(&photo, now_ms()).await.unwrap();
    assert_eq!(news.revision(shop), first + 2);
}

#[laravel::test]
async fn f021_as4_5_a_sale_says_what_is_tracked_and_its_photos(app: Application) {
    let picture = light_photo(40, 30);
    let (f, photo) = tracked(&app, &picture).await;
    let shift = read(&app, "/shifts/current", &f.ana.token).await;
    let sale = &shift["sales"][0];
    let [cleaning, package] = [&sale["lines"][0], &sale["lines"][1]];
    assert_eq!(cleaning["tracked"], true);
    assert_eq!(cleaning["asks_photo"], "required");
    assert_eq!(cleaning["no_photo"], Value::Null);
    let shown = json!([{
        "id": photo.id, "piece": 1, "sha256": fingerprint(&picture), "state": "waiting",
    }]);
    assert_eq!(cleaning["photos"], shown);
    for line in [package, &package["parts"][0], &package["parts"][1]] {
        assert_eq!(line["tracked"], false);
        assert_eq!(line["asks_photo"], "no");
        assert_eq!(line["photos"], json!([]));
    }
    assert_eq!(sale["order"]["number"], 1);
    assert_eq!(sale.get("name"), None);
}

#[laravel::test]
async fn f021_fr003_an_item_keeps_what_it_asked_for_when_it_was_sold(app: Application) {
    let (f, _) = tracked(&app, &light_photo(40, 30)).await;
    let mut shoes = f.sells.shoes.clone();
    update!(shoes {
        asks_photo: Asks::Optional
    })
    .await
    .unwrap();

    let queue = read(&app, "/queue", &f.ana.token).await;
    assert_eq!(queue["orders"][0]["items"][0]["asks_photo"], "required");
    let shift = read(&app, "/shifts/current", &f.ana.token).await;
    assert_eq!(shift["sales"][0]["lines"][0]["asks_photo"], "required");
}

#[laravel::test]
async fn f021_as3_3_a_sale_without_an_order_has_its_name(app: Application) {
    let f = shoes(&app).await;
    let mut without = f.shoes("required", "required");
    without["no_photo"] = json!("camera");
    let answer = f
        .answer(&app, &f.sale(2, &[without], Some("Mrs. Reyes")))
        .await;
    let shift = read(&app, "/shifts/current", &f.ana.token).await;
    for sale in [&answer["body"], &shift["sales"][0]] {
        assert_eq!(sale["name"], "Mrs. Reyes");
        assert_eq!(sale.get("order"), None);
        assert_eq!(sale["lines"][0]["no_photo"], "camera");
    }
}
