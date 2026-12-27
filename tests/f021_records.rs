//! 021 US2 over `POST /records`: the photos of a sale by what the tablet asked for. Their files
//! arrive later (`f021_sending.rs`).

use crate::f021_common;

use app::models::{NoPhoto, SaleLine, SaleLinePart, ServicePhoto};
use f021_common::f018::f014::f010::f003::{count, last_sale};
use f021_common::f018::f014::f013::ask;
use f021_common::f018::f014::*;
use f021_common::f018::*;
use f021_common::photos::light_photo;
use f021_common::shoes::{Shoes, shoes};
use f021_common::{asking, fingerprint, with_photos, with_photos_of};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const DAY: i64 = 24 * 60 * MINUTE;

/// `line` with `photos` pictures of different sizes of its first single item, taken a second apart, the
/// last a second before the sale.
fn taken(line: Value, photos: u32) -> Value {
    taken_of(line, 1, photos)
}

/// The same for its single item number `piece`.
fn taken_of(line: Value, piece: i64, photos: u32) -> Value {
    let files: Vec<Vec<u8>> = (0..photos).map(|n| light_photo(20 + 2 * n, 20)).collect();
    let before = (1..=i64::from(photos)).rev().map(|s| s * 1_000);
    let named: Vec<(&[u8], i64)> = files.iter().map(Vec::as_slice).zip(before).collect();
    with_photos_of(line, piece, &named)
}

/// `line` sold `quantity` times.
fn times(mut line: Value, quantity: i64) -> Value {
    line["quantity"] = json!(quantity);
    line
}

/// `sold` with why it has no photo.
fn without(mut sold: Value, why: &str) -> Value {
    sold["no_photo"] = json!(why);
    sold
}

async fn refused(f: &Shoes, app: &Application, lines: &[Value]) -> Value {
    let sales = count("sales").await;
    let response = ask(app, &f.ana.token, &f.sale(9, lines, None)).await;
    let answer = response.json();
    assert_eq!(count("sales").await, sales);
    // What no record can say is refused before it is read.
    if response.status() == 422 {
        return answer;
    }
    assert_eq!(answer["results"][0]["result"], "refused", "{answer}");
    answer["results"][0]["body"].clone()
}

async fn stored(f: &Shoes, app: &Application, seq: i64, lines: &[Value]) {
    let answer = f.answer(app, &f.sale(seq, lines, None)).await;
    assert_eq!(answer["result"], "stored", "{answer}");
}

async fn lines() -> Vec<SaleLine> {
    let lines = SaleLine::query().filter(SaleLine::sale_id.eq(last_sale().await.id));
    lines.order_by(SaleLine::line_no).get().await.unwrap()
}

async fn photos() -> Vec<ServicePhoto> {
    let sale = last_sale().await;
    ServicePhoto::of_sales([sale.id]).await.unwrap()
}

/// The single item and the place of each of `photos`.
fn places<'a>(photos: impl IntoIterator<Item = &'a ServicePhoto>) -> Vec<(i64, i64)> {
    let places = photos.into_iter().map(|p| (p.piece, p.position));
    places.collect()
}

#[laravel::test]
async fn f021_as2_1_a_required_photo_must_be_there(app: Application) {
    let f = shoes(&app).await;
    let sachet = line(&f.kit.product, 1, 1_500, &[]);
    let body = refused(&f, &app, &[sachet, f.shoes("required", "no")]).await;
    assert_eq!(body["code"], "photo_needed", "{body}");
    assert_eq!(
        body["errors"]["lines.1"],
        json!(["Shoe cleaning needs a photo."])
    );

    let body = refused(&f, &app, &[f.pair("required", "no")]).await;
    assert_eq!(body["code"], "photo_needed", "{body}");
    assert!(body["errors"]["lines.0.parts.0"].is_array(), "{body}");

    // The photo comes before the name.
    let body = refused(&f, &app, &[f.shoes("required", "required")]).await;
    assert_eq!(body["code"], "photo_needed", "{body}");

    stored(&f, &app, 2, &[taken(f.shoes("required", "no"), 1)]).await;
    assert_eq!(photos().await.len(), 1);
}

#[laravel::test]
async fn f021_as2_1_each_single_item_needs_its_photo(app: Application) {
    let f = shoes(&app).await;
    let three = times(f.shoes("required", "no"), 3);
    let without_two = taken_of(taken(three, 2), 3, 1);
    let body = refused(&f, &app, std::slice::from_ref(&without_two)).await;
    assert_eq!(body["code"], "photo_needed", "{body}");
    assert_eq!(
        body["errors"]["lines.0"],
        json!(["Shoe cleaning 2 needs a photo."])
    );
    stored(&f, &app, 2, &[taken_of(without_two, 2, 1)]).await;
    assert_eq!(places(&photos().await), [(1, 1), (1, 2), (2, 1), (3, 1)]);
}

#[laravel::test]
async fn f021_fr007_a_photo_is_of_an_item_that_is_there(app: Application) {
    let f = shoes(&app).await;
    let two = taken(times(f.shoes("optional", "no"), 2), 1);
    for piece in [0, 3] {
        let body = refused(&f, &app, &[taken_of(two.clone(), piece, 1)]).await;
        assert_eq!(body["code"], "invalid", "{piece}: {body}");
    }
    let mut nameless = two;
    nameless["photos"][0]
        .as_object_mut()
        .unwrap()
        .remove("piece");
    let body = refused(&f, &app, &[nameless]).await;
    assert_eq!(body["code"], "invalid", "{body}");
}

#[laravel::test]
async fn f021_as2_1_a_sale_that_waited_without_its_photo_is_held(app: Application) {
    let f = shoes(&app).await;
    let sent = [f.sale(2, &[f.shoes("required", "no")], None)];
    assert_eq!(outcomes(&app, &sent).await, ["cannot_store"]);
    assert_eq!(count("sales").await, 0);

    // The owner takes it as it is.
    f.decide(&app, 2, "accept").await;
    assert_eq!(count("sales").await, 1);
    assert_eq!(lines().await[0].no_photo, None);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f021_as2_2_an_optional_photo_may_be_left_out(app: Application) {
    let f = shoes(&app).await;
    let empty = taken(f.shoes("optional", "no"), 0);
    let sent = [
        f.sale(2, &[f.shoes("optional", "no")], None),
        f.sale(3, &[empty], None),
    ];
    assert_eq!(outcomes(&app, &sent).await, ["stored"; 2]);
    assert_eq!(count("service_photos").await, 0);
}

#[laravel::test]
async fn f021_as2_4_an_item_has_up_to_five_photos_in_their_order(app: Application) {
    let f = shoes(&app).await;
    let shoes = f.shoes("required", "no");
    let body = refused(&f, &app, &[taken(shoes.clone(), 6)]).await;
    assert_eq!(body["code"], "invalid", "{body}");

    let one = light_photo(20, 20);
    let twice = with_photos(shoes.clone(), &[(&one, 2_000), (&one, 1_000)]);
    let body = refused(&f, &app, &[twice]).await;
    assert_eq!(body["code"], "invalid", "{body}");

    stored(&f, &app, 2, &[taken(shoes, 5)]).await;
    let kept = photos().await;
    let at = last_sale().await.ts_ms;
    let expected: Vec<(i64, String, i64)> = (0..5)
        .map(|n| {
            let photo = light_photo(20 + 2 * n, 20);
            let place = i64::from(n) + 1;
            (place, fingerprint(&photo), at - (6 - place) * 1_000)
        })
        .collect();
    let kept: Vec<_> = kept
        .into_iter()
        .map(|p| (p.position, p.sha256, p.taken_ms))
        .collect();
    assert_eq!(kept, expected);
}

#[laravel::test]
async fn f021_as2_4_each_single_item_has_five_and_a_sale_has_no_limit(app: Application) {
    let f = shoes(&app).await;
    let six = times(f.shoes("required", "no"), 6);
    let full = (1..=6).fold(six, |line, piece| taken_of(line, piece, 5));
    let one_more = with_photos_of(full.clone(), 4, &[(&light_photo(60, 60), 1_000)]);
    let body = refused(&f, &app, &[one_more]).await;
    assert_eq!(body["code"], "invalid", "{body}");
    stored(&f, &app, 2, &[full]).await;
    assert_eq!(photos().await.len(), 30);
}

#[laravel::test]
async fn f021_as2_5_two_of_one_item_have_their_own_photos(app: Application) {
    let f = shoes(&app).await;
    let (black, white) = (light_photo(20, 20), light_photo(24, 20));
    let two = times(f.shoes("required", "no"), 2);
    // The same picture may be on both, and the first one may get another after the second.
    let two = with_photos_of(two, 1, &[(&black, 5_000)]);
    let two = with_photos_of(two, 2, &[(&white, 4_000), (&black, 3_000)]);
    let two = with_photos_of(two, 1, &[(&white, 2_000)]);
    stored(&f, &app, 2, &[two]).await;

    assert_eq!(lines().await.len(), 1);
    let photos = photos().await;
    let of = |piece: i64| {
        let mine = photos.iter().filter(|p| p.piece == piece);
        mine.map(|p| p.sha256.clone()).collect::<Vec<_>>()
    };
    assert_eq!(of(1), [fingerprint(&black), fingerprint(&white)]);
    assert_eq!(of(2), [fingerprint(&white), fingerprint(&black)]);
    assert_eq!(places(&photos), [(1, 1), (1, 2), (2, 1), (2, 2)]);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f021_as2_8_the_reason_for_no_photo_is_kept_with_the_line(app: Application) {
    let f = shoes(&app).await;
    let mut pair = f.pair("required", "no");
    pair["parts"][0]["no_photo"] = json!("space");
    let camera = without(f.shoes("required", "no"), "camera");
    stored(&f, &app, 2, &[camera, pair]).await;
    let kept = lines().await;
    assert_eq!(kept[0].no_photo, Some(NoPhoto::Camera));
    assert_eq!(kept[1].no_photo, None, "the parts of a package have it");
    let parts = SaleLinePart::of(&kept).await.unwrap();
    assert_eq!(parts[0].no_photo, Some(NoPhoto::Space));
    assert_history_agrees().await;
}

#[laravel::test]
async fn f021_as2_8_a_reason_is_only_for_a_required_photo_that_is_missing(app: Application) {
    let f = shoes(&app).await;
    let bad = [
        (f.shoes("optional", "no"), "camera"),
        (f.shoes("no", "no"), "space"),
        (taken(f.shoes("required", "no"), 1), "camera"),
        (
            taken_of(taken(times(f.shoes("required", "no"), 2), 1), 2, 1),
            "camera",
        ),
        // Only the owner skips, at the Counter.
        (f.shoes("required", "no"), "skipped"),
    ];
    for (line, why) in bad {
        let body = refused(&f, &app, &[without(line, why)]).await;
        assert_eq!(body["code"], "invalid", "{why}: {body}");
    }
}

#[laravel::test]
async fn f021_as2_8_the_reason_covers_what_has_no_photo(app: Application) {
    let f = shoes(&app).await;
    let two = taken(times(f.shoes("required", "no"), 2), 1);
    stored(&f, &app, 2, &[without(two, "camera")]).await;
    assert_eq!(lines().await[0].no_photo, Some(NoPhoto::Camera));
    assert_eq!(places(&photos().await), [(1, 1)]);
}

#[laravel::test]
async fn f021_as2_11_items_in_a_package_are_numbered_over_all_of_its_line(app: Application) {
    let f = shoes(&app).await;
    let parts = vec![part(&f.sells.shoes, 1), part(&f.sells.ironing, 2)];
    let both = package(&f.kit, "Fresh set", 28_000, parts).await;
    // The package twice, so two to clean and four to iron.
    let sold = |shoes: i64, ironing: i64| {
        let part = |item, quantity, pieces| {
            let part = asking(holds(item, quantity), "required", "no", false);
            (1..=pieces).fold(part, |part, piece| taken_of(part, piece, 1))
        };
        let parts = [
            part(&f.sells.shoes, 1, shoes),
            part(&f.sells.ironing, 2, ironing),
        ];
        line(&both, 2, 28_000, &parts)
    };
    let body = refused(&f, &app, &[sold(2, 3)]).await;
    assert_eq!(body["code"], "photo_needed", "{body}");
    assert_eq!(
        body["errors"]["lines.0.parts.1"],
        json!(["Ironing 4 needs a photo."])
    );
    let body = refused(&f, &app, &[sold(2, 5)]).await;
    assert_eq!(body["code"], "invalid", "{body}");

    stored(&f, &app, 2, &[sold(2, 4)]).await;
    let (parts, photos) = (
        SaleLinePart::of(&lines().await).await.unwrap(),
        photos().await,
    );
    let of_part =
        |part: &SaleLinePart| places(photos.iter().filter(|p| p.sale_part_id == Some(part.id)));
    assert_eq!(of_part(&parts[0]), [(1, 1), (2, 1)]);
    assert_eq!(of_part(&parts[1]), [(1, 1), (2, 1), (3, 1), (4, 1)]);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f021_fr007_a_photo_nobody_asked_for_is_refused(app: Application) {
    let f = shoes(&app).await;
    let mut package = taken(f.pair("required", "no"), 1);
    package["parts"][0] = taken(package["parts"][0].clone(), 1);
    let sachet = taken(line(&f.kit.product, 1, 1_500, &[]), 1);
    for line in [taken(f.shoes("no", "no"), 1), package, sachet] {
        let body = refused(&f, &app, &[line]).await;
        assert_eq!(body["code"], "invalid", "{body}");
    }
}

#[laravel::test]
async fn f021_fr016_a_photo_says_how_long_before_the_sale_it_was_taken(app: Application) {
    let f = shoes(&app).await;
    let photo = light_photo(20, 20);
    let before = |ms: i64| with_photos(f.shoes("required", "no"), &[(&photo, ms)]);
    for wrong in [-1, DAY + 1] {
        let body = refused(&f, &app, &[before(wrong)]).await;
        assert_eq!(body["code"], "invalid", "{body}");
    }
    for (seq, right) in [(2, 0), (3, DAY)] {
        stored(&f, &app, seq, &[before(right)]).await;
    }
    let sold_ms = last_sale().await.ts_ms;
    let photos = ServicePhoto::query().order_by(ServicePhoto::taken_ms);
    let taken: Vec<i64> = photos
        .get()
        .await
        .unwrap()
        .iter()
        .map(|p| p.taken_ms)
        .collect();
    assert_eq!(taken, [sold_ms - DAY, sold_ms]);

    let mut unreadable = before(1_000);
    unreadable["photos"][0]["sha256"] = json!("ABC");
    let body = refused(&f, &app, &[unreadable]).await;
    assert_eq!(body["code"], "invalid", "{body}");
}

#[laravel::test]
async fn f021_fr009_a_record_sent_twice_has_its_photos_once(app: Application) {
    let f = shoes(&app).await;
    let sent = [f.sale(2, &[taken(f.shoes("required", "no"), 2)], None)];
    assert_eq!(outcomes(&app, &sent).await, ["stored"]);
    outcomes(&app, &sent).await;
    assert_eq!(count("sales").await, 1);
    assert_eq!(count("service_photos").await, 2);
}

#[laravel::test]
async fn f021_as2_7_a_held_sale_says_what_it_has_of_what_was_asked(app: Application) {
    let f = shoes(&app).await;
    let lines = [
        taken(f.shoes("required", "no"), 2),
        f.shoes("required", "required"),
        without(f.shoes("required", "no"), "camera"),
        f.pair("required", "no"),
        taken(times(f.shoes("required", "no"), 2), 1),
    ];
    let sent = [f.sale(2, &lines, None)];
    assert_eq!(outcomes(&app, &sent).await, ["cannot_store"]);

    let page = app
        .get(f.kit.pos.path("/held"))
        .acting_as(&f.kit.pos.owner)
        .await
        .assert_inertia();
    let sale = &page.prop("open").unwrap()[0]["content"];
    assert_eq!(sale["name_missing"], true);
    let said = |sold: &Value| {
        let keys = ["photos", "no_photo", "photo_missing"];
        json!(keys.map(|key| sold[key].clone()))
    };
    let lines = &sale["lines"];
    assert_eq!(said(&lines[0]), json!([2, null, false]));
    assert_eq!(said(&lines[1]), json!([0, null, true]));
    assert_eq!(said(&lines[2]), json!([0, "camera", false]));
    assert_eq!(said(&lines[3]), json!([0, null, false]));
    assert_eq!(said(&lines[3]["parts"][0]), json!([0, null, true]));
    assert_eq!(said(&lines[4]), json!([1, null, true]), "one of two");
}
