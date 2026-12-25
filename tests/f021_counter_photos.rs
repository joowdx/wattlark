//! 021 US2 at the Counter: the owner's photo from a file is made smaller first, and goes with the
//! sale it was taken for.

mod f021_common;

use app::actions::catalogue_items::ItemChanges;
use app::actions::item_asks::AskedChanges;
use app::models::{Asks, CatalogueItem, NoPhoto, SaleLine, SaleLinePart, ServicePhoto};
use app::support::pictures::photo;
use f021_common::f018::f014::f010::f003::{count, last_sale, line_error, submit_key};
use f021_common::f018::f014::*;
use f021_common::f018::*;
use f021_common::photos::{camera_photo, corners, file, light_photo};
use f021_common::{Services, services};
use image::ImageFormat;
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

/// `value` as the page puts it in a form with files: `lines[0][photos][1]`.
fn fields(name: &str, value: &Value, form: &mut Vec<(String, String)>) {
    let inside = |key: &dyn std::fmt::Display| match name {
        "" => key.to_string(),
        name => format!("{name}[{key}]"),
    };
    match value {
        Value::Object(map) => map.iter().for_each(|(k, v)| fields(&inside(k), v, form)),
        Value::Array(all) => (0..).zip(all).for_each(|(i, v)| {
            let i: usize = i;
            fields(&inside(&i), v, form);
        }),
        Value::Null => form.push((name.to_owned(), String::new())),
        Value::Bool(yes) => form.push((name.to_owned(), u8::from(*yes).to_string())),
        Value::String(text) => form.push((name.to_owned(), text.clone())),
        number => form.push((name.to_owned(), number.to_string())),
    }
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

    /// One Shoe cleaning with what the owner took for it.
    fn shoes(&self, taken: Value) -> Value {
        with(line(&self.sells.shoes, 1, 25_000, &[]), taken)
    }

    /// One Fresh pair with what the owner took for its Shoe cleaning.
    fn pair(&self, taken: Value) -> Value {
        let shoes = with(holds(&self.sells.shoes, 1), taken);
        let parts = [shoes, holds(&self.kit.pos.detergent, 1)];
        line(&self.sells.package, 1, 30_000, &parts)
    }

    /// The owner sells `lines` in cash with `photos`; the page it lands on.
    async fn sells(&self, app: &Application, lines: &[Value], photos: &[&[u8]]) -> AssertablePage {
        let key = submit_key(app, &self.kit.pos.owner, &self.kit.pos).await;
        self.sent(app, &key, lines, photos).await
    }

    async fn sent(
        &self,
        app: &Application,
        key: &str,
        lines: &[Value],
        photos: &[&[u8]],
    ) -> AssertablePage {
        let mut sale = in_cash(lines);
        sale["shift_id"] = Value::Null;
        sale["submit_key"] = json!(key);
        for none in ["version_id", "reference", "name"] {
            sale[none] = Value::Null;
        }
        let mut form = Vec::new();
        fields("", &sale, &mut form);
        let mut request = app.post(self.kit.pos.path("/sales")).form(form);
        for (i, photo) in photos.iter().enumerate() {
            let photo = Attachment::from_data(photo.to_vec(), "photo.jpg");
            request = request.attach(&format!("photos[{i}]"), photo);
        }
        request
            .acting_as(&self.kit.pos.owner)
            .from(&self.kit.pos.counter())
            .follow_redirects()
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

/// First of all: the framework reads the files of a form as one list, and numbers deep in its lines
/// (research R9).
#[laravel::test]
async fn f021_as2_5_each_line_and_part_gets_its_own_photos(app: Application) {
    let disk = storage::fake("service-photos").unwrap();
    let shop = counter(Asks::Required).await;
    let files = [(40, 30), (30, 40), (50, 20), (20, 50)].map(|(w, h)| light_photo(w, h));
    let lines = [
        shop.shoes(json!({ "photos": [2, 0] })),
        shop.shoes(json!({ "photos": [1] })),
        shop.pair(json!({ "photos": [3] })),
    ];
    let page = shop
        .sells(&app, &lines, &files.each_ref().map(Vec::as_slice))
        .await;
    page.missing("errors.lines");

    let sale = last_sale().await;
    let lines = SaleLine::query().filter(SaleLine::sale_id.eq(sale.id));
    let lines = lines.order_by(SaleLine::line_no).get().await.unwrap();
    let parts = SaleLinePart::of(&lines).await.unwrap();
    let shoes = parts.iter().find(|p| p.item_id == shop.sells.shoes.id);
    let part = Some(shoes.unwrap().id);
    let photos = photos().await;
    let kept = |line: usize, part, position| {
        let here = |p: &&ServicePhoto| {
            (p.sale_line_id, p.sale_part_id, p.position) == (lines[line].id, part, position)
        };
        photos.iter().find(here).unwrap()
    };
    let places = [
        (kept(0, None, 1), 2),
        (kept(0, None, 2), 0),
        (kept(1, None, 1), 1),
        (kept(2, part, 1), 3),
    ];
    assert_eq!(photos.len(), places.len());
    for (photo, file) in places {
        assert_eq!(photo.taken_ms, sale.ts_ms);
        disk.assert_contents(&photo.path(), &files[file]).await;
        assert!(disk.exists(&photo.small_path()).await.unwrap());
    }
    assert_eq!(count("service_photo_files").await, 4);
}

#[laravel::test]
async fn f021_as2_9_a_file_of_the_owner_comes_back_smaller_and_is_not_kept(app: Application) {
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
    for table in ["service_photos", "service_photo_files", "sales"] {
        assert_eq!(count(table).await, 0);
    }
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
    let nothing = json!({});
    let page = shop.sells(&app, &[shop.shoes(nothing.clone())], &[]).await;
    let words = Some("Shoe cleaning needs a photo.".to_owned());
    assert_eq!(line_error(&page, "lines.0"), words);
    let page = shop.sells(&app, &[shop.pair(nothing)], &[]).await;
    assert_eq!(line_error(&page, "lines.0.parts.0"), words);
    assert_eq!(count("sales").await, 0);

    let skipped = json!({ "skip_photo": true });
    let lines = [shop.shoes(skipped.clone()), shop.pair(skipped)];
    shop.sells(&app, &lines, &[]).await;
    let skipped = Some(NoPhoto::Skipped);
    let lines = SaleLine::query().order_by(SaleLine::line_no).get().await;
    let lines = lines.unwrap();
    assert_eq!([lines[0].no_photo, lines[1].no_photo], [skipped, None]);
    let parts = SaleLinePart::of(&lines).await.unwrap();
    let shoes = parts.iter().find(|p| p.item_id == shop.sells.shoes.id);
    assert_eq!(shoes.unwrap().no_photo, skipped);
}

/// The page may still show what an item asked for before the owner changed it.
#[laravel::test]
async fn f021_as2_1_a_skip_that_is_not_needed_any_more_says_nothing(app: Application) {
    let shop = counter(Asks::Optional).await;
    let skipped = json!({ "skip_photo": true });
    let lines = [shop.shoes(skipped.clone()), shop.pair(skipped)];
    shop.sells(&app, &lines, &[]).await;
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
    let photo = light_photo(40, 30);
    let words = Some("Shoe cleaning does not ask for a photo. Remove it.".to_owned());
    let taken = json!({ "photos": [0] });
    let page = shop
        .sells(&app, &[shop.shoes(taken.clone())], &[&photo])
        .await;
    assert_eq!(line_error(&page, "lines.0.photos"), words);
    let page = shop.sells(&app, &[shop.pair(taken)], &[&photo]).await;
    assert_eq!(line_error(&page, "lines.0.parts"), words);
    assert_eq!(count("sales").await, 0);
}

#[laravel::test]
async fn f021_as2_4_five_photos_on_a_line_and_twenty_in_a_sale(app: Application) {
    let _disk = storage::fake("service-photos").unwrap();
    let shop = counter(Asks::Optional).await;
    let files: Vec<Vec<u8>> = (0..21).map(|i| light_photo(40 + i, 30)).collect();
    let files: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
    let line = |places: std::ops::Range<usize>| {
        shop.shoes(json!({ "photos": places.collect::<Vec<_>>() }))
    };
    let page = shop.sells(&app, &[line(0..6)], &files[..6]).await;
    let words = Some("Shoe cleaning can have up to 5 photos.".to_owned());
    assert_eq!(line_error(&page, "lines.0.photos"), words);

    let four = [line(0..5), line(5..10), line(10..15), line(15..20)];
    let mut five = four.to_vec();
    five.push(line(20..21));
    shop.sells(&app, &five, &files).await;
    assert_eq!(count("sales").await, 0);

    shop.sells(&app, &four, &files[..20]).await;
    assert_eq!(count("service_photo_files").await, 20);
}

/// Whoever sends the form, what is kept is as light as from a tablet.
#[laravel::test]
async fn f021_fr024_the_photos_of_a_sale_are_checked_again(app: Application) {
    let _disk = storage::fake("service-photos").unwrap();
    let shop = counter(Asks::Required).await;
    let light = light_photo(40, 30);
    let not_light = [
        light_photo(1700, 300),
        file(corners(40, 30), ImageFormat::Png),
        b"no picture".to_vec(),
    ];
    let words = "This picture cannot be read. Try another file.";
    for photo in &not_light {
        let lines = [
            shop.shoes(json!({ "photos": [0] })),
            shop.shoes(json!({ "photos": [1] })),
        ];
        let page = shop.sells(&app, &lines, &[&light, photo]).await;
        assert_eq!(line_error(&page, "lines.1.photos"), Some(words.to_owned()));
    }
    let page = shop
        .sells(&app, &[shop.shoes(json!({ "photos": [1] }))], &[&light])
        .await;
    assert_eq!(line_error(&page, "lines.0.photos"), Some(words.to_owned()));
    assert_eq!(count("sales").await, 0);
}

#[laravel::test]
async fn f021_as2_5_a_sale_sent_twice_keeps_its_photos_once(app: Application) {
    let _disk = storage::fake("service-photos").unwrap();
    let shop = counter(Asks::Required).await;
    let key = submit_key(&app, &shop.kit.pos.owner, &shop.kit.pos).await;
    let photo = light_photo(40, 30);
    let lines = [shop.shoes(json!({ "photos": [0] }))];
    for _ in 0..2 {
        shop.sent(&app, &key, &lines, &[&photo]).await;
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
    let taken = json!({ "photos": [0] });
    let lines = [
        shop.shoes(skipped.clone()),
        shop.shoes(taken),
        shop.pair(skipped),
    ];
    let page = shop.sells(&app, &lines, &[&light_photo(40, 30)]).await;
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
