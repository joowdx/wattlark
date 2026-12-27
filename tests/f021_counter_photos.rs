//! 021 US2 at the Counter: the owner's photo from a file is made smaller first, and goes with the
//! single item it was taken for.

use crate::f021_common;

use app::actions::catalogue_items::ItemChanges;
use app::actions::item_asks::AskedChanges;
use app::models::{Asks, CatalogueItem, NoPhoto, SaleLine, SaleLinePart, ServicePhoto};
use app::services::photo_drafts;
use app::support::pictures::photo;
use app::support::sha256_hex;
use f021_common::f018::f014::f010::f003::{count, last_sale, line_error, submit_key};
use f021_common::f018::f014::*;
use f021_common::f018::*;
use f021_common::photos::{camera_photo, corners, light_photo};
use f021_common::{Services, services};
use laravel::http::client::Attachment;
use laravel::inertia::AssertablePage;
use laravel::storage;
use laravel::str::Uuid;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

struct Counter {
    kit: Kit,
    sells: Services,
}

/// The shop's Counter with no shift open, whose Shoe cleaning asks for a photo as said.
async fn counter(shoes: Asks) -> Counter {
    let kit = f010::kit().await;
    let sells = services(&kit).await;
    let shop = Counter { kit, sells };
    shop.asks(&shop.sells.shoes, shoes).await;
    shop
}

impl Counter {
    async fn asks(&self, item: &CatalogueItem, photo: Asks) {
        let asked = AskedChanges {
            photo: Some(photo),
            ..AskedChanges::default()
        };
        let changes = ItemChanges {
            asked,
            ..ItemChanges::default()
        };
        change(&self.kit, item, changes).await;
    }

    /// Shoe cleanings with what the owner took for them.
    fn shoes(&self, quantity: i64, taken: Value) -> Value {
        with(line(&self.sells.shoes, quantity, 25_000, &[]), taken)
    }

    /// Fresh pairs with what the owner took for the Shoe cleaning in each.
    fn pairs(&self, quantity: i64, taken: Value) -> Value {
        let shoes = with(holds(&self.sells.shoes, 1), taken);
        let parts = [shoes, holds(&self.kit.pos.detergent, 1)];
        line(&self.sells.package, quantity, 30_000, &parts)
    }

    /// The picture as a draft that the owner chose for single item `piece`.
    async fn chosen(&self, piece: i64, picture: &[u8]) -> Value {
        let picture = picture.to_vec().into();
        let sha256 = photo_drafts::keep(self.kit.pos.shop.id, picture).await;
        json!({ "piece": piece, "sha256": sha256.unwrap() })
    }

    /// The owner sells `lines` in cash; the page it lands on.
    async fn sells(&self, app: &Application, lines: &[Value]) -> AssertablePage {
        let key = submit_key(app, &self.kit.pos.owner, &self.kit.pos).await;
        self.sent(app, &key, lines).await
    }

    async fn sent(&self, app: &Application, key: &str, lines: &[Value]) -> AssertablePage {
        let mut sale = in_cash(lines);
        sale["shift_id"] = Value::Null;
        sale["submit_key"] = json!(key);
        app.post(self.kit.pos.path("/sales"))
            .acting_as(&self.kit.pos.owner)
            .from(&self.kit.pos.counter())
            .follow_redirects()
            .json(&sale)
            .header("accept", "text/html")
            .await
            .assert_inertia()
    }

    fn smaller(&self, app: &Application, photo: Vec<u8>) -> TestRequest {
        app.post(self.kit.pos.path("/photos"))
            .header("accept", "application/json")
            .attach("photo", Attachment::from_data(photo, "shoes"))
    }
}

fn with(mut line: Value, taken: Value) -> Value {
    let fields = taken.as_object().unwrap().clone();
    line.as_object_mut().unwrap().extend(fields);
    line
}

async fn photos() -> Vec<ServicePhoto> {
    ServicePhoto::of_sales([last_sale().await.id])
        .await
        .unwrap()
}

/// A small picture unlike any other `i`.
fn picture(i: u32) -> Vec<u8> {
    light_photo(40 + i, 30)
}

#[laravel::test]
async fn f021_as2_13_each_single_item_has_the_photos_taken_for_it(app: Application) {
    let disk = storage::fake("service-photos").unwrap();
    let shop = counter(Asks::Optional).await;
    let files: Vec<Vec<u8>> = (0..5).map(picture).collect();
    let mut chosen = Vec::new();
    for (piece, file) in [(3, 0), (1, 1), (3, 2), (2, 3), (1, 4)] {
        chosen.push(shop.chosen(piece, &files[file]).await);
    }
    // The same picture may show two items.
    chosen.push(shop.chosen(2, &files[0]).await);
    let lines = [
        shop.shoes(3, json!({ "photos": chosen[..3] })),
        shop.pairs(2, json!({ "photos": chosen[3..] })),
    ];
    shop.sells(&app, &lines).await.missing("errors.lines");

    let sale = last_sale().await;
    let lines = SaleLine::query().filter(SaleLine::sale_id.eq(sale.id));
    let lines = lines.order_by(SaleLine::line_no).get().await.unwrap();
    let parts = SaleLinePart::of(&lines).await.unwrap();
    let shoes = parts.iter().find(|p| p.item_id == shop.sells.shoes.id);
    let part = Some(shoes.unwrap().id);
    let photos = photos().await;
    let places = [
        (0, None, 1, 1, 1),
        (0, None, 3, 1, 0),
        (0, None, 3, 2, 2),
        (1, part, 1, 1, 4),
        (1, part, 2, 1, 3),
        (1, part, 2, 2, 0),
    ];
    assert_eq!(photos.len(), places.len());
    for (line, part, piece, position, file) in places {
        let here = |p: &&ServicePhoto| {
            (p.sale_line_id, p.sale_part_id) == (lines[line].id, part)
                && (p.piece, p.position) == (piece, position)
        };
        let photo = photos.iter().find(here).unwrap();
        assert_eq!(photo.taken_ms, sale.ts_ms);
        disk.assert_contents(&photo.path(), &files[file]).await;
        assert!(disk.exists(&photo.small_path()).await.unwrap());
    }
    assert_eq!(count("service_photo_files").await, 6);
}

#[laravel::test]
async fn f021_as2_9_a_file_of_the_owner_comes_back_smaller_and_waits_for_its_sale(
    app: Application,
) {
    let disk = storage::fake("service-photos").unwrap();
    let shop = counter(Asks::Required).await;
    let large = camera_photo(&corners(4000, 3000), 6);
    let answer = shop
        .smaller(&app, large.clone())
        .acting_as(&shop.kit.pos.owner)
        .await;
    answer.assert_status(200);
    answer.assert_header("content-type", "image/jpeg");
    // What `light` gives is looked at in `f021_pictures`.
    let light = photo::light(large).await.unwrap();
    assert_eq!(answer.text(), String::from_utf8_lossy(&light));
    let sha256 = sha256_hex(&light);
    answer.assert_header("etag", &format!("\"{sha256}\""));
    let draft = format!("drafts/{}/{sha256}.jpg", shop.kit.pos.shop.id);
    disk.assert_contents(&draft, &light).await;
    for table in ["service_photos", "service_photo_files", "sales"] {
        assert_eq!(count(table).await, 0);
    }

    let taken = json!({ "photos": [{ "piece": 1, "sha256": sha256 }] });
    shop.sells(&app, &[shop.shoes(1, taken)]).await;
    disk.assert_contents(&photos().await[0].path(), &light)
        .await;
}

#[laravel::test]
async fn f021_fr024_a_file_that_cannot_be_used_says_why(app: Application) {
    let shop = counter(Asks::Required).await;
    let cut = light_photo(400, 300)[..300].to_vec();
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 9"></svg>"#.to_vec();
    let refused = [
        (
            vec![0; 10 * 1024 * 1024 + 1],
            "This picture is over 10 MB. Export a smaller one.",
        ),
        (cut, "This picture cannot be read. Try another file."),
        (
            b"%PDF-1.7".to_vec(),
            "This kind of file cannot be used. Choose a JPEG, PNG, WebP or AVIF.",
        ),
        (svg, "Choose a photo. An SVG is a drawing."),
    ];
    for (file, words) in refused {
        let answer = shop
            .smaller(&app, file)
            .acting_as(&shop.kit.pos.owner)
            .await;
        answer.assert_status(422);
        let body: Value = answer.json();
        assert_eq!(body["errors"]["photo"][0], words);
    }
}

#[laravel::test]
async fn f021_as2_1_the_counter_needs_a_required_photo_or_skip(app: Application) {
    let _disk = storage::fake("service-photos").unwrap();
    let shop = counter(Asks::Required).await;
    let first = json!({ "photos": [shop.chosen(1, &picture(0)).await] });
    let words = |words: &str| Some(format!("{words} needs a photo."));
    let page = shop.sells(&app, &[shop.shoes(1, json!({}))]).await;
    assert_eq!(line_error(&page, "lines.0"), words("Shoe cleaning"));
    let page = shop.sells(&app, &[shop.shoes(2, first.clone())]).await;
    assert_eq!(line_error(&page, "lines.0"), words("Shoe cleaning 2"));
    let page = shop.sells(&app, &[shop.pairs(2, first.clone())]).await;
    assert_eq!(
        line_error(&page, "lines.0.parts.0"),
        words("Shoe cleaning 2")
    );
    assert_eq!(count("sales").await, 0);

    let skipped = with(first, json!({ "skip_photo": true }));
    let lines = [shop.shoes(2, skipped.clone()), shop.pairs(2, skipped)];
    shop.sells(&app, &lines).await;
    let skipped = Some(NoPhoto::Skipped);
    let lines = SaleLine::query().order_by(SaleLine::line_no).get().await;
    let lines = lines.unwrap();
    assert_eq!([lines[0].no_photo, lines[1].no_photo], [skipped, None]);
    let parts = SaleLinePart::of(&lines).await.unwrap();
    let shoes = parts.iter().find(|p| p.item_id == shop.sells.shoes.id);
    assert_eq!(shoes.unwrap().no_photo, skipped);
    assert_eq!(photos().await.len(), 2);
}

/// The page may still show what an item asked for before the owner changed it.
#[laravel::test]
async fn f021_as2_1_a_skip_that_is_not_needed_any_more_says_nothing(app: Application) {
    let shop = counter(Asks::Optional).await;
    let skipped = json!({ "skip_photo": true });
    let lines = [shop.shoes(1, skipped.clone()), shop.pairs(1, skipped)];
    shop.sells(&app, &lines).await;
    let lines = SaleLine::query().get().await.unwrap();
    assert_eq!(lines.len(), 2);
    let parts = SaleLinePart::of(&lines).await.unwrap();
    assert!(lines.iter().all(|line| line.no_photo.is_none()));
    assert!(parts.iter().all(|part| part.no_photo.is_none()));
}

#[laravel::test]
async fn f021_fr007_photos_on_an_item_that_asks_for_none_are_refused(app: Application) {
    let _disk = storage::fake("service-photos").unwrap();
    let shop = counter(Asks::No).await;
    let words = Some("Shoe cleaning does not ask for a photo. Remove it.".to_owned());
    let taken = json!({ "photos": [shop.chosen(1, &picture(0)).await] });
    let page = shop.sells(&app, &[shop.shoes(1, taken.clone())]).await;
    assert_eq!(line_error(&page, "lines.0.photos"), words);
    let page = shop.sells(&app, &[shop.pairs(1, taken)]).await;
    assert_eq!(line_error(&page, "lines.0.parts"), words);
    assert_eq!(count("sales").await, 0);
}

#[laravel::test]
async fn f021_as2_13_five_photos_on_a_single_item_and_no_limit_in_a_sale(app: Application) {
    let _disk = storage::fake("service-photos").unwrap();
    let shop = counter(Asks::Optional).await;
    let mut chosen = Vec::new();
    for i in 0..25 {
        let piece = i64::from(i / 5) + 1;
        chosen.push(shop.chosen(piece, &picture(i)).await);
    }
    let mut six = chosen[..5].to_vec();
    six.push(shop.chosen(1, &picture(25)).await);
    let page = shop
        .sells(&app, &[shop.shoes(5, json!({ "photos": six }))])
        .await;
    let words = Some("Shoe cleaning 1 can have up to 5 photos.".to_owned());
    assert_eq!(line_error(&page, "lines.0.photos"), words);
    assert_eq!(count("sales").await, 0);

    let line = shop.shoes(5, json!({ "photos": chosen }));
    shop.sells(&app, &[line]).await;
    assert_eq!(count("service_photo_files").await, 25);
}

#[laravel::test]
async fn f021_as2_13_a_photo_that_is_gone_is_chosen_again(app: Application) {
    let _disk = storage::fake("service-photos").unwrap();
    let shop = counter(Asks::Optional).await;
    let here = shop.chosen(1, &picture(0)).await;
    let elsewhere = photo_drafts::keep(Uuid::nil(), picture(1).into()).await;
    let elsewhere = json!({ "piece": 2, "sha256": elsewhere.unwrap() });
    let never = json!({ "piece": 2, "sha256": "0".repeat(64) });
    let words = Some("Choose this photo again.".to_owned());
    for gone in [elsewhere, never] {
        let taken = json!({ "photos": [here, gone] });
        let page = shop.sells(&app, &[shop.shoes(2, taken.clone())]).await;
        assert_eq!(line_error(&page, "lines.0.photos.1"), words);
        let lines = [shop.shoes(1, json!({})), shop.pairs(2, taken)];
        let page = shop.sells(&app, &lines).await;
        assert_eq!(line_error(&page, "lines.1.parts.0.photos.1"), words);
    }
    assert_eq!(count("sales").await, 0);
}

/// The fingerprint is a part of the place of a file.
#[laravel::test]
async fn f021_fr024_what_is_no_fingerprint_is_refused(app: Application) {
    let _disk = storage::fake("service-photos").unwrap();
    let shop = counter(Asks::Optional).await;
    let sha256 = shop.chosen(1, &picture(0)).await["sha256"].clone();
    let around = format!("../{}/{}", shop.kit.pos.shop.id, sha256.as_str().unwrap());
    for wrong in [around, "A".repeat(64), String::new()] {
        let taken = json!({ "photos": [{ "piece": 1, "sha256": wrong }] });
        let page = shop.sells(&app, &[shop.shoes(1, taken)]).await;
        assert!(line_error(&page, "lines.0.photos.0.sha256").is_some());
    }
    assert_eq!(count("sales").await, 0);
}

#[laravel::test]
async fn f021_as2_5_a_sale_sent_twice_keeps_its_photos_once(app: Application) {
    let _disk = storage::fake("service-photos").unwrap();
    let shop = counter(Asks::Required).await;
    let key = submit_key(&app, &shop.kit.pos.owner, &shop.kit.pos).await;
    let taken = json!({ "photos": [shop.chosen(1, &picture(0)).await] });
    let lines = [shop.shoes(1, taken)];
    for _ in 0..2 {
        shop.sent(&app, &key, &lines).await;
    }
    for table in ["sales", "service_photos", "service_photo_files"] {
        assert_eq!(count(table).await, 1, "{table}");
    }
}

#[laravel::test]
async fn f021_fr024_only_the_owner_makes_a_photo_smaller(app: Application) {
    let shop = counter(Asks::Required).await;
    let photo = light_photo(40, 30);
    let ana = shop
        .smaller(&app, photo.clone())
        .acting_as(&shop.kit.pos.ana);
    ana.await.assert_status(403);
    let other = app
        .post(format!("/shops/{}/photos", Uuid::nil()))
        .acting_as(&shop.kit.pos.owner)
        .header("accept", "application/json")
        .attach("photo", Attachment::from_data(photo, "shoes"));
    other.await.assert_status(404);
}

/// The list of sales says it at the line, so the owner need not open each sale.
#[laravel::test]
async fn f021_as2_8_the_owner_sees_a_line_without_its_required_photo(app: Application) {
    let _disk = storage::fake("service-photos").unwrap();
    let shop = counter(Asks::Required).await;
    let skipped = json!({ "skip_photo": true });
    let taken = json!({ "photos": [shop.chosen(1, &picture(0)).await] });
    let lines = [
        shop.shoes(1, skipped.clone()),
        shop.shoes(1, taken),
        shop.pairs(1, skipped),
    ];
    let page = shop.sells(&app, &lines).await;
    let lines = &page.prop("sales").unwrap()[0]["lines"];
    assert_eq!(lines[0]["no_photo"], "skipped");
    assert_eq!(lines[1]["no_photo"], Value::Null);
    assert_eq!(lines[2]["no_photo"], Value::Null);
    let parts = lines[2]["parts"].as_array().unwrap();
    let of = |item: Uuid| parts.iter().find(|p| p["item_id"] == item.to_string());
    assert_eq!(of(shop.sells.shoes.id).unwrap()["no_photo"], "skipped");
    assert_eq!(
        of(shop.kit.pos.detergent.id).unwrap()["no_photo"],
        Value::Null
    );
}
