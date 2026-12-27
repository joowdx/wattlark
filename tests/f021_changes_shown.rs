//! 021 US5: a photo that changed after the sale, as the owner sees it: on the sale, in the change
//! history, and while it waits.

use crate::f021_common;

use app::actions::Made;
use app::actions::void_requests;
use app::models::{Order, ServicePhoto};
use f021_common::f018::f014::f010::f003::last_sale;
use f021_common::f018::f014::f010::{PHONE_TOKEN, api_get};
use f021_common::f018::f014::f013::{SECOND_TOKEN, second_tablet, send_from, sign_in_on};
use f021_common::f018::f014::*;
use f021_common::f018::line;
use f021_common::photos::light_photo;
use f021_common::shoes::{Shoes, deliver, shoes};
use f021_common::{asking, fingerprint, with_photos};
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const ONE: &[u8] = b"one";
const TWO: &[u8] = b"two";

/// Order 1 of record 2: `quantity` tracked Shoe cleanings, the first sold with `photos`.
async fn sold(app: &Application, quantity: i64, asks: &str, photos: &[&[u8]]) -> Shoes {
    let f = shoes(app).await;
    let photos: Vec<_> = photos.iter().map(|photo| (*photo, 1_000)).collect();
    let cleaning = line(&f.sells.shoes, quantity, 25_000, &[]);
    let mut cleaning = with_photos(asking(cleaning, asks, "no", true), &photos);
    if photos.is_empty() && asks == "required" {
        cleaning["no_photo"] = json!("camera");
    }
    let mut sale = f.sale(2, &[cleaning], None);
    sale["data"]["order_number"] = json!(1);
    assert_eq!(outcomes(app, &[sale]).await, ["stored"]);
    f
}

fn changing(piece: i64, removes: Option<&[u8]>, adds: Option<&[u8]>) -> Value {
    let mut data = json!({ "order": { "key": key(2) }, "line": 1, "piece": piece });
    if let Some(photo) = removes {
        data["removes"] = json!(fingerprint(photo));
    }
    if let Some(photo) = adds {
        data["adds"] = json!({ "sha256": fingerprint(photo), "before_ms": 3_000 });
    }
    data
}

/// Record `seq` of `data`, made `seq` minutes after the shift began: what became of it.
async fn later(app: &Application, f: &Shoes, seq: i64, data: Value) -> String {
    let record = f.ana.record(seq, "photos", f.from + seq * MINUTE, data);
    outcomes(app, &[record]).await.remove(0)
}

/// The steps marked `minute` minutes after the shift began, as record `seq`.
async fn marked(app: &Application, f: &Shoes, seq: i64, minute: i64, steps: &[Value]) {
    let record = f
        .ana
        .record(seq, "queue", f.from + minute * MINUTE, marks(2, steps));
    assert_eq!(outcomes(app, &[record]).await, ["stored"]);
}

/// Ben starts the order on the other tablet, `minute` minutes after the shift began.
async fn started_by_ben(app: &Application, f: &Shoes, minute: i64) {
    second_tablet(&f.kit).await;
    let ben = sign_in_on(app, SECOND_TOKEN, "ben").await;
    let id = order(1).await.order.id;
    let steps = json!({ "order": { "id": id }, "steps": [step("started")] });
    let mut record = ben.record(1_001, "queue", f.from + minute * MINUTE, steps);
    record["time_certain"] = json!(false);
    send_from(app, SECOND_TOKEN, &[record]).await;
}

/// The sale as the page of its order and the page of its shift show it.
async fn sales(app: &Application, f: &Shoes) -> [Value; 2] {
    let sale = last_sale().await;
    let order = Order::query().filter(Order::sale_id.eq(sale.id));
    let order = order.first_or_fail().await.unwrap();
    let open = async |path: String| {
        let page = app.get(path).acting_as(&f.kit.pos.owner).await;
        page.assert_inertia()
    };
    let order = open(format!("/orders/{}", order.id)).await;
    let shift = open(format!("/shifts/{}", sale.shift_id.unwrap())).await;
    [
        order.prop("sale").unwrap().clone(),
        shift.prop("sales").unwrap()[0].clone(),
    ]
}

/// The first record that waits, as the owner sees it.
async fn waiting(app: &Application, f: &Shoes) -> Value {
    let page = app
        .get(f.kit.pos.path("/held"))
        .acting_as(&f.kit.pos.owner)
        .await
        .assert_inertia();
    page.prop("open").unwrap()[0]["content"].clone()
}

#[laravel::test]
async fn f021_as5_5_each_change_says_what_who_and_when(app: Application) {
    let _disk = storage::fake("service-photos").unwrap();
    let [old, new] = [light_photo(40, 30), light_photo(30, 40)];
    let f = sold(&app, 2, "optional", &[&old]).await;
    assert_eq!(
        later(&app, &f, 3, changing(1, Some(&old), Some(&new))).await,
        "stored"
    );
    let mut uncertain = f.ana.record(
        4,
        "photos",
        f.from + 4 * MINUTE,
        changing(2, None, Some(TWO)),
    );
    uncertain["time_certain"] = json!(false);
    assert_eq!(outcomes(&app, &[uncertain]).await, ["stored"]);
    deliver(&app, PHONE_TOKEN, 2, &old).await.assert_status(201);

    let photos = ServicePhoto::of_sales([last_sale().await.id])
        .await
        .unwrap();
    let replaced = photos
        .iter()
        .find(|p| p.sha256 == fingerprint(&old))
        .unwrap();
    for sale in sales(&app, &f).await {
        let changes = &sale["photo_changes"];
        assert_eq!(changes.as_array().unwrap().len(), 2, "{changes}");
        let last = &changes[0];
        assert_eq!(last["change"], "added");
        assert_eq!(last["item"], format!("{} 2", f.sells.shoes.name));
        assert_eq!(last["photo"]["sha256"], fingerprint(TWO));
        assert_eq!(last["photo"]["with_change"], true);
        assert_eq!(last["time_certain"], false);
        assert_eq!(last["photo"]["time_certain"], false);

        let first = &changes[1];
        assert_eq!(first["change"], "replaced");
        assert_eq!(first["item"], format!("{} 1", f.sells.shoes.name));
        assert_eq!(first["photo"]["id"], json!(replaced.id), "the old one");
        assert_eq!(first["photo"]["state"], "here");
        assert_eq!(first["photo"]["with_change"], false);
        assert_eq!(first["photo"]["time_certain"], true);
        assert_eq!(first["by"], "ana");
        assert_eq!(first["phone"], f.kit.phone.name);
        assert_eq!(first["ts_ms"], f.from + 3 * MINUTE);
        assert_eq!(first["late"], true);
        assert_eq!(first["time_certain"], true);
        assert_eq!(first["after_start"], false);

        let shown = sale["lines"][0]["photos"].as_array().unwrap();
        let shown: Vec<_> = shown.iter().map(|p| p["sha256"].clone()).collect();
        assert_eq!(shown, [json!(fingerprint(&new)), json!(fingerprint(TWO))]);
        assert_eq!(sale["lines"][0]["photos"][1]["time_certain"], false);
    }
    let path = format!("/photos/{}", replaced.id);
    let opened = app.get(&path).acting_as(&f.kit.pos.owner).await;
    opened.assert_ok();
    let path = format!("/service-photos/{}", replaced.id);
    let of_app = api_get(&app, &path, &f.ana.token);
    of_app.await.assert_status(404);
}

#[laravel::test]
async fn f021_as5_5_an_earlier_start_that_arrives_later_marks_the_change(app: Application) {
    let f = sold(&app, 1, "optional", &[]).await;
    assert_eq!(
        later(&app, &f, 3, changing(1, None, Some(ONE))).await,
        "stored"
    );
    assert_eq!(
        later(&app, &f, 9, changing(1, None, Some(TWO))).await,
        "stored"
    );
    started_by_ben(&app, &f, 5).await;
    for sale in sales(&app, &f).await {
        let changes = &sale["photo_changes"];
        assert_eq!(changes[0]["after_start"], true, "made after it");
        assert_eq!(changes[1]["after_start"], false, "made before it");
        assert_eq!(sale["lines"][0]["photos"].as_array().unwrap().len(), 2);
    }
}

#[laravel::test]
async fn f021_as5_5_no_photo_goes_once_it_has_one(app: Application) {
    let f = sold(&app, 1, "required", &[]).await;
    let why = async || {
        let [order, shift] = sales(&app, &f).await;
        let page = owner_page(&app, &f.kit, "queue").await.assert_inertia();
        let item = page.prop("orders").unwrap()[0]["items"][0].clone();
        [&order["lines"][0], &shift["lines"][0], &item].map(|sold| sold["no_photo"].clone())
    };
    assert_eq!(why().await, ["camera", "camera", "camera"]);
    assert_eq!(
        later(&app, &f, 3, changing(1, None, Some(ONE))).await,
        "stored"
    );
    assert_eq!(why().await, [Value::Null, Value::Null, Value::Null]);
}

/// The tablet that made the change has the picture, not the one that made the sale.
#[laravel::test]
async fn f021_as5_5_an_added_photo_waits_on_the_tablet_that_took_it(app: Application) {
    let f = sold(&app, 1, "optional", &[ONE]).await;
    assert_eq!(
        later(&app, &f, 3, changing(1, None, Some(TWO))).await,
        "stored"
    );
    let states = async || {
        let [order, _] = sales(&app, &f).await;
        let photos = order["lines"][0]["photos"].as_array().unwrap().clone();
        let states = photos
            .iter()
            .map(|p| p["state"].as_str().unwrap().to_owned());
        states.collect::<Vec<_>>()
    };
    assert_eq!(states().await, ["waiting", "waiting"]);
}

#[laravel::test]
async fn f021_as5_5_the_change_history_says_it_in_words(app: Application) {
    let f = sold(&app, 2, "optional", &[ONE]).await;
    for (seq, data) in [
        (3, changing(1, Some(ONE), Some(TWO))),
        (4, changing(2, None, Some(ONE))),
        (5, changing(1, Some(TWO), None)),
    ] {
        assert_eq!(later(&app, &f, seq, data).await, "stored");
    }
    let page = app.get("/system").acting_as(&f.kit.pos.owner).await;
    let page = page.assert_inertia();
    let said = page.prop("history").unwrap().as_array().unwrap().iter();
    let said = said.map(|row| row["what"].as_str().unwrap().to_owned());
    let said: Vec<String> = said.filter(|what| what.starts_with("Photo ")).collect();
    let (item, device) = (&f.sells.shoes.name, &f.kit.phone.name);
    assert_eq!(
        said,
        [
            format!("Photo removed from {item} 1 of order 1 — device: {device}"),
            format!("Photo added to {item} 2 of order 1 — device: {device}"),
            format!("Photo of {item} 1 of order 1 replaced — device: {device}"),
        ]
    );
}

async fn waits(app: &Application, asks: &str, photos: &[&[u8]], data: Value) -> Value {
    let f = sold(app, 1, asks, photos).await;
    assert_eq!(later(app, &f, 3, data).await, "cannot_store");
    let waits = waiting(app, &f).await;
    assert_eq!(waits["item"], f.sells.shoes.name);
    assert_eq!(waits["order"]["number"], 1);
    assert_eq!(waits["undo_first"], false);
    json!([waits["change"], waits["why"]])
}

#[laravel::test]
async fn f021_as5_5_one_that_waits_says_the_item_had_five(app: Application) {
    let five: [&[u8]; 5] = [ONE, TWO, b"three", b"four", b"five"];
    let said = waits(&app, "optional", &five, changing(1, None, Some(b"six"))).await;
    assert_eq!(said, json!(["added", "photos_full"]));
}

#[laravel::test]
async fn f021_as5_5_one_that_waits_says_the_photo_was_changed(app: Application) {
    let replace = changing(1, Some(TWO), Some(b"six"));
    let said = waits(&app, "optional", &[ONE], replace).await;
    assert_eq!(said, json!(["replaced", "photo_changed"]));
}

#[laravel::test]
async fn f021_as5_5_one_that_waits_says_it_was_the_only_photo(app: Application) {
    let said = waits(&app, "required", &[ONE], changing(1, Some(ONE), None)).await;
    assert_eq!(said, json!(["removed", "photo_needed"]));
}

#[laravel::test]
async fn f021_as5_5_one_made_after_the_start_says_to_undo_it(app: Application) {
    let f = sold(&app, 1, "optional", &[ONE]).await;
    marked(&app, &f, 3, 5, &[step("started")]).await;
    assert_eq!(
        later(&app, &f, 9, changing(1, None, Some(TWO))).await,
        "cannot_store"
    );
    let waits = waiting(&app, &f).await;
    assert_eq!(waits["why"], "photos_locked");
    assert_eq!(waits["undo_first"], true);

    let undo = json!({ "step": "undo", "undoes": { "key": key(3) } });
    marked(&app, &f, 10, 10, &[undo]).await;
    let waits = waiting(&app, &f).await;
    assert_eq!(waits["why"], "photos_locked", "it had started then");
    assert_eq!(waits["undo_first"], false);
}

/// Accepting it can never work, so nothing is said of the start.
#[laravel::test]
async fn f021_as5_5_one_of_a_voided_order_says_so(app: Application) {
    let f = sold(&app, 1, "optional", &[ONE]).await;
    let owner = &f.kit.pos.owner;
    let made = Made::at(f.from + 5 * MINUTE);
    void_requests::request(owner, &last_sale().await, "Wrong item", None, &made)
        .await
        .unwrap();
    assert_eq!(
        later(&app, &f, 9, changing(1, None, Some(TWO))).await,
        "cannot_store"
    );
    let waits = waiting(&app, &f).await;
    assert_eq!(waits["why"], "sale_voided");
    assert_eq!(waits["undo_first"], false);
}

/// The same service on two lines: numbered as the opened order numbers them.
#[laravel::test]
async fn f021_as5_5_an_item_has_its_number_in_the_order(app: Application) {
    let f = shoes(&app).await;
    let one = || asking(line(&f.sells.shoes, 1, 25_000, &[]), "optional", "no", true);
    let mut sale = f.sale(2, &[one(), one()], None);
    sale["data"]["order_number"] = json!(1);
    assert_eq!(outcomes(&app, &[sale]).await, ["stored"]);
    let second = |removes, adds| {
        let mut data = changing(1, removes, adds);
        data["line"] = json!(2);
        data
    };
    let added = later(&app, &f, 3, second(None, Some(ONE))).await;
    assert_eq!(added, "stored");
    let called = format!("{} 2", f.sells.shoes.name);
    for sale in sales(&app, &f).await {
        assert_eq!(sale["photo_changes"][0]["item"], called);
    }
    let gone = later(&app, &f, 4, second(Some(TWO), None)).await;
    assert_eq!(gone, "cannot_store");
    assert_eq!(waiting(&app, &f).await["item"], called);
}

#[laravel::test]
async fn f021_fr029_the_tablets_know_which_item_has_a_change_that_waits(app: Application) {
    let f = sold(&app, 1, "optional", &[ONE]).await;
    let queue = async || {
        let queue = api_get(&app, "/queue", &f.ana.token).await;
        let queue: Value = queue.json();
        let waits = queue["orders"][0]["items"][0]["change_waiting"].clone();
        (waits, queue["revision"].as_i64().unwrap())
    };
    assert_eq!(queue().await.0, false);
    marked(&app, &f, 3, 5, &[step("started")]).await;
    for (seq, answer) in [(9, "refuse"), (10, "accept")] {
        let photo = [seq as u8];
        assert_eq!(
            later(&app, &f, seq, changing(1, None, Some(&photo))).await,
            "cannot_store"
        );
        let (waits, before) = queue().await;
        assert_eq!(waits, true);
        if answer == "accept" {
            let undo = json!({ "step": "undo", "undoes": { "key": key(3) } });
            marked(&app, &f, 11, 11, &[undo]).await;
        }
        f.decide(&app, seq, answer).await;
        let (waits, after) = queue().await;
        assert_eq!(waits, false, "{answer}");
        assert!(after > before, "{answer}");
    }
}
