//! 024 US2: a sale with add-ons, on a tablet and at the Counter: what is taken, its price, the stock,
//! the photos, the name and the order.

use crate::f024_common;

use app::models::{
    Asks, CatalogueItem, NoPhoto, Sale, SaleAddOn, SaleLine, ServicePhoto, SoldAs, StockEntry,
    StockType,
};
use app::services::order_replay::Stage;
use f024_common::f018::f014::f010::f003::voids::{decide, latest_request, request_void};
use f024_common::f018::f014::f010::f003::{count, last_sale, submit_key};
use f024_common::f018::f014::f010::{record, refused, stored};
use f024_common::f018::f014::{Kit, stage};
use f024_common::f018::{fulls, in_cash, line};
use f024_common::f021::photos::light_photo;
use f024_common::f021::{asking, with_photos_of};
use f024_common::*;
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// `quantity` Deep Cleanings with `add_ons`, as the tablet sends them.
fn deep(care: &Care, quantity: i64, add_ons: &[Value]) -> Value {
    with_add_ons(line(&care.deep, quantity, DEEP, &[]), add_ons)
}

async fn total(app: &Application, token: &str, lines: &[Value]) -> i64 {
    stored(app, token, "sale", in_cash(lines)).await;
    last_sale().await.total_minor
}

/// What was taken with the last sale: the single item, the name, how many and the price of one.
async fn add_ons() -> Vec<(i64, String, i64, i64)> {
    let of_lines = SaleAddOn::by_line(kept().await).into_values().flatten();
    of_lines
        .map(|a| (a.piece, a.item_name, a.quantity, a.unit_price_minor))
        .collect()
}

async fn kept() -> Vec<SaleAddOn> {
    SaleAddOn::of([last_sale().await.id]).await.unwrap()
}

async fn on_hand(kit: &Kit, item: &CatalogueItem) -> i64 {
    StockEntry::on_hand_all(kit.pos.shop.id).await.unwrap()[&item.id]
}

/// The tablet's sale of `lines` is refused with `message` on `field`.
async fn turned_down(app: &Application, token: &str, lines: &[Value], field: &str, message: &str) {
    let sales = count("sales").await;
    let body = refused(app, token, "sale", in_cash(lines), "price_changed").await;
    let said = &body["errors"][field][0];
    assert_eq!(said, message, "{body}");
    assert_eq!(count("sales").await, sales);
    assert_eq!(count("sale_add_ons").await, 0);
}

/// A sale of `lines` that no tablet can send.
async fn invalid(app: &Application, token: &str, lines: &[Value]) {
    let answer = record(app, token, "sale", in_cash(lines)).await;
    let body = answer.json();
    let code = match &body["code"] {
        Value::Null => &body["results"][0]["body"]["code"],
        code => code,
    };
    assert_eq!(code, "invalid", "{body}");
    assert_eq!(count("sales").await, 0);
}

/// The owner sells `lines` at the Counter in cash; the page it lands on.
async fn counter(app: &Application, kit: &Kit, lines: &[Value]) -> AssertablePage {
    let mut sale = in_cash(lines);
    let shift = app::models::Shift::open_in(kit.pos.shop.id).await.unwrap();
    sale["shift_id"] = json!(shift.map(|s| s.id));
    sale["submit_key"] = json!(submit_key(app, &kit.pos.owner, &kit.pos).await);
    let answer = app
        .post(kit.pos.path("/sales"))
        .acting_as(&kit.pos.owner)
        .from(&kit.pos.counter());
    let answer = answer.json(&sale).header("accept", "text/html");
    answer.follow_redirects().await.assert_inertia()
}

#[laravel::test]
async fn f024_as2_5_each_single_item_keeps_its_own_add_ons(app: Application) {
    let (_, care, token) = Box::pin(selling(&app)).await;
    let taken_with = [
        taken(1, &care.rush, 1, RUSH),
        taken(2, &care.sole, 1, SOLE),
        taken(2, &care.laces, 2, LACES),
    ];
    let total = total(&app, &token, &[deep(&care, 2, &taken_with)]).await;
    assert_eq!(total, 2 * DEEP + RUSH + SOLE + 2 * LACES);
    let named = |piece, name: &str, quantity, price| (piece, name.to_owned(), quantity, price);
    let first = named(1, "Rush Service", 1, RUSH);
    let mut second = add_ons().await;
    assert_eq!(second.remove(0), first);
    second.sort();
    assert_eq!(
        second,
        [
            named(2, "Laces", 2, LACES),
            named(2, "Sole Unyellowing", 1, SOLE)
        ]
    );
    let lines = last_sale().await.lines().await.unwrap();
    assert_eq!(lines.len(), 1);
    assert_eq!((lines[0].quantity, lines[0].unit_price_minor), (2, DEEP));
    assert_checked().await;
}

#[laravel::test]
async fn f024_as2_7_an_add_on_of_a_package_is_on_top(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    let picks = [&care.shelf.ariel, &care.shelf.downy];
    let full = fulls(&kit, &care.full, 2, picks);
    let full = with_add_ons(full, &[taken(2, &care.rush, 1, RUSH)]);
    assert_eq!(total(&app, &token, &[full]).await, 2 * 18_000 + RUSH);
    let lines = last_sale().await.lines().await.unwrap();
    assert_eq!(lines[0].unit_price_minor, 18_000);
    let parts = app::models::SaleLinePart::of(&lines).await.unwrap();
    let names: Vec<_> = parts.iter().map(|p| p.item_name.as_str()).collect();
    assert_eq!(names, ["Wash", "Dry", "Ariel", "Downy"]);
    assert_eq!(add_ons().await, [(2, "Rush Service".to_owned(), 1, RUSH)]);
    assert_checked().await;
}

#[laravel::test]
async fn f024_as2_8_a_product_add_on_leaves_the_stock_and_comes_back(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    let before = on_hand(&kit, &care.laces).await;
    let taken_with = [
        taken(1, &care.laces, 1, LACES),
        taken(2, &care.laces, 2, LACES),
    ];
    total(&app, &token, &[deep(&care, 2, &taken_with)]).await;
    assert_eq!(on_hand(&kit, &care.laces).await, before - 3);

    let sale = last_sale().await;
    let sold = StockEntry::query().filter(StockEntry::r#type.eq(StockType::Sold));
    let sold = sold.get().await.unwrap();
    let mut of: Vec<_> = sold.iter().map(|e| (e.sale_id, e.sale_add_on_id)).collect();
    of.sort();
    let mut want: Vec<_> = kept().await.iter().map(|a| a.id).collect();
    want.sort();
    let want: Vec<_> = want
        .into_iter()
        .map(|id| (Some(sale.id), Some(id)))
        .collect();
    assert_eq!(of, want);

    let page = app.get(format!("/items/{}/stock", care.laces.id));
    let page = page.acting_as(&kit.pos.owner).await.assert_inertia();
    page.equals("entries.0.with", "Deep Cleaning")
        .equals("entries.1.with", "Deep Cleaning");

    request_void(&app, &kit.pos.owner, &kit.pos, &sale, "Wrong shoes").await;
    decide(&app, &kit.pos, &latest_request(&sale).await, "approve", "").await;
    assert_eq!(on_hand(&kit, &care.laces).await, before);
    assert_checked().await;
}

#[laravel::test]
async fn f024_as2_9_add_ons_count_with_the_rest_against_what_is_on_hand(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    let left = on_hand(&kit, &care.laces).await;
    let with = |quantity| deep(&care, 1, &[taken(1, &care.laces, quantity, LACES)]);
    let alone = line(&care.laces, left - 2, LACES, &[]);

    let sale = in_cash(&[with(3), alone.clone()]);
    let body = refused(&app, &token, "sale", sale, "out_of_stock").await;
    let said = body["errors"]["lines.0.add_ons.0.item_id"][0].clone();
    assert!(said.as_str().unwrap().contains("Laces"), "{body}");
    assert_eq!(count("sales").await, 0);

    total(&app, &token, &[with(2), alone]).await;
    assert_eq!(on_hand(&kit, &care.laces).await, 0);
    assert_checked().await;
}

#[laravel::test]
async fn f024_as2_10_an_add_on_asks_as_if_it_was_sold_alone(app: Application) {
    let (_, care, token) = Box::pin(selling(&app)).await;
    // The line asks for nothing: only its add-on does, for the second single item.
    let sole = asking(taken(2, &care.sole, 1, SOLE), "required", "required", true);
    let one = deep(&care, 2, std::slice::from_ref(&sole));
    let without = in_cash(std::slice::from_ref(&one));
    let body = refused(&app, &token, "sale", without, "photo_needed").await;
    assert_eq!(body["message"], "Deep Cleaning 2 needs a photo.");

    let photo = light_photo(20, 20);
    let photos: [(&[u8], i64); 1] = [(&photo, 1_000)];
    let mut sale = in_cash(&[with_photos_of(one.clone(), 1, &photos)]);
    sale["name"] = json!("Rosa");
    // That photo is of the single item that nothing asks for.
    let body = refused(&app, &token, "sale", sale.clone(), "invalid").await;
    assert!(body["errors"]["lines.0.photos"].is_array(), "{body}");

    sale["lines"] = json!([with_photos_of(one, 2, &photos)]);
    sale["name"] = Value::Null;
    refused(&app, &token, "sale", sale.clone(), "name_needed").await;
    sale["name"] = json!("Rosa");
    stored(&app, &token, "sale", sale).await;
    let sold = last_sale().await;
    let photos = ServicePhoto::of_sales([sold.id]).await.unwrap();
    let of: Vec<_> = photos.iter().map(|p| (p.piece, p.sale_part_id)).collect();
    assert_eq!(of, [(2, None)]);
    let kept = kept().await;
    assert!(kept[0].tracked);
    assert_eq!(kept[0].asks_photo, Asks::Required);
    let order = app::models::Order::query().first_or_fail().await.unwrap();
    assert_eq!(order.sale_id, sold.id);
    assert_eq!(stage(order.number).await, Stage::ToDo);
    assert_checked().await;
}

#[laravel::test]
async fn f024_as2_10_the_reason_for_no_photo_is_with_what_requires_it(app: Application) {
    let (_, care, token) = Box::pin(selling(&app)).await;
    let sole = asking(taken(1, &care.sole, 1, SOLE), "required", "no", false);
    let mut with_reason = sole.clone();
    with_reason["no_photo"] = json!("camera");
    let offers = |add_on: &Value| {
        let one = deep(&care, 1, std::slice::from_ref(add_on));
        asking(one, "optional", "no", false)
    };

    let mut on_the_line = offers(&sole);
    on_the_line["no_photo"] = json!("camera");
    invalid(&app, &token, &[on_the_line]).await;
    let without = in_cash(&[offers(&sole)]);
    refused(&app, &token, "sale", without, "photo_needed").await;
    let requires = asking(offers(&with_reason), "required", "no", false);
    invalid(&app, &token, &[requires]).await;

    total(&app, &token, &[offers(&with_reason)]).await;
    assert_eq!(kept().await[0].no_photo, Some(NoPhoto::Camera));
    let lines = last_sale().await.lines().await.unwrap();
    assert_eq!(lines[0].no_photo, None);
    assert_checked().await;
}

#[laravel::test]
async fn f024_as2_10_an_add_on_of_a_package_can_have_photos(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    let rush = asking(taken(1, &care.rush, 1, RUSH), "optional", "no", true);
    let picks = [&care.shelf.ariel, &care.shelf.downy];
    let full = with_add_ons(fulls(&kit, &care.full, 1, picks), &[rush]);
    let photo = light_photo(20, 20);
    let full = with_photos_of(full, 1, &[(&photo, 1_000)]);
    total(&app, &token, &[full]).await;
    let photos = ServicePhoto::of_sales([last_sale().await.id]).await;
    let photos = photos.unwrap();
    assert_eq!(photos.len(), 1);
    assert_eq!((photos[0].piece, photos[0].sale_part_id), (1, None));
    assert_checked().await;
}

#[laravel::test]
async fn f024_as2_11_an_add_on_not_offered_or_at_another_price_is_refused(app: Application) {
    let (_, care, token) = Box::pin(selling(&app)).await;
    let field = "lines.0.add_ons.0.item_id";
    let premium = line(&care.premium, 1, 49_900, &[]);
    let premium = with_add_ons(premium, &[taken(1, &care.sole, 1, SOLE)]);
    let message = "Sole Unyellowing is no longer offered with Premium Cleaning.";
    turned_down(&app, &token, &[premium], field, message).await;

    let cheap = deep(&care, 1, &[taken(1, &care.sole, 1, 100)]);
    let message = "Sole Unyellowing is now ₱150.00.";
    turned_down(&app, &token, &[cheap], field, message).await;
}

#[laravel::test]
async fn f024_as2_12_what_the_owner_changed_is_named_first(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    let taken_with = [
        taken(1, &care.water, 1, WATER),
        taken(1, &care.rush, 1, RUSH),
        taken(1, &care.laces, 1, LACES),
    ];
    let sale = [deep(&care, 1, &taken_with)];
    reprice(&kit, &care.rush, 12_000).await;
    offer(&kit, &care.deep, &[&care.rush, &care.laces]).await;
    active(&kit, &care.laces, false).await;

    let body = refused(&app, &token, "sale", in_cash(&sale), "price_changed").await;
    let said = |at: usize| body["errors"][format!("lines.0.add_ons.{at}.item_id")][0].clone();
    assert_eq!(
        said(0),
        "Water Repellent is no longer offered with Deep Cleaning."
    );
    assert_eq!(said(1), "Rush Service is now ₱120.00.");
    assert_eq!(said(2), "Laces is no longer offered with Deep Cleaning.");
    assert_eq!(count("sales").await, 0);

    let after = deep(&care, 1, &[taken(1, &care.rush, 1, 12_000)]);
    assert_eq!(total(&app, &token, &[after]).await, DEEP + 12_000);
}

#[laravel::test]
async fn f024_as2_12_an_item_no_longer_sold_alone_is_named_first(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    sold_as(&kit, &care.sole, SoldAs::AddOn).await;
    let alone = line(&care.sole, 1, SOLE, &[]);
    let message = "Sole Unyellowing is not sold on its own any more.";
    turned_down(&app, &token, &[alone], "lines.0.item_id", message).await;
    // With another item it is sold as before.
    let with = deep(&care, 1, &[taken(1, &care.sole, 1, SOLE)]);
    assert_eq!(total(&app, &token, &[with]).await, DEEP + SOLE);
}

#[laravel::test]
async fn f024_as2_12_an_add_on_that_is_now_a_choice_only_is_not_offered(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    // An item that is off the price list keeps no add-on from being one.
    active(&kit, &care.deep, false).await;
    sold_as(&kit, &care.sole, SoldAs::Choice).await;
    active(&kit, &care.deep, true).await;
    let with = deep(&care, 1, &[taken(1, &care.sole, 1, SOLE)]);
    let message = "Sole Unyellowing is no longer offered with Deep Cleaning.";
    let field = "lines.0.add_ons.0.item_id";
    turned_down(&app, &token, &[with], field, message).await;
}

#[laravel::test]
async fn f024_as2_13_the_counter_sells_the_same(app: Application) {
    let (kit, care, _) = Box::pin(selling(&app)).await;
    asks(&kit, &care.sole, Asks::Required, Asks::No, true).await;
    let mut sole = taken(2, &care.sole, 1, SOLE);
    let lines = |sole: &Value| {
        [deep(
            &care,
            2,
            &[sole.clone(), taken(1, &care.laces, 2, LACES)],
        )]
    };
    let page = counter(&app, &kit, &lines(&sole)).await;
    assert_eq!(count("sales").await, 0);
    let needs = "Deep Cleaning 2 needs a photo.";
    assert_eq!(says(&page, "lines.0").as_deref(), Some(needs));

    sole["skip_photo"] = json!(true);
    counter(&app, &kit, &lines(&sole)).await;
    let sale = last_sale().await;
    assert_eq!(sale.total_minor, 2 * DEEP + SOLE + 2 * LACES);
    let kept = kept().await;
    let sole = kept.iter().find(|a| a.item_id == care.sole.id).unwrap();
    // What its item asks for now, whatever the page had.
    assert_eq!(
        (sole.asks_photo, sole.tracked, sole.no_photo),
        (Asks::Required, true, Some(NoPhoto::Skipped))
    );
    assert_checked().await;
}

#[laravel::test]
async fn f024_as2_20_one_only_twice_with_one_single_item_is_refused(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    let twice = [deep(&care, 2, &[taken(1, &care.sole, 2, SOLE)])];
    let message = "Only one Sole Unyellowing can be taken with one Deep Cleaning.";
    turned_down(&app, &token, &twice, "lines.0.add_ons.0.item_id", message).await;
    one_only(&kit, &care.sole, false).await;
    assert_eq!(total(&app, &token, &twice).await, 2 * DEEP + 2 * SOLE);
}

#[laravel::test]
async fn f024_fr012_what_no_page_and_no_app_can_send_is_refused(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    let laces = |piece, quantity| taken(piece, &care.laces, quantity, LACES);
    let ariel = line(&care.shelf.ariel, 1, 1_500, &[]);
    invalid(&app, &token, &[with_add_ons(ariel, &[laces(1, 1)])]).await;
    for add_ons in [
        vec![laces(2, 1)],
        vec![laces(0, 1)],
        vec![laces(1, 1), laces(1, 1)],
        vec![laces(1, 0)],
        vec![laces(1, 100)],
        vec![taken(1, &kit.pos.wash, 1, 6_000)],
        vec![taken(1, &care.full, 1, 18_000)],
        vec![asking(laces(1, 1), "no", "no", true)],
    ] {
        invalid(&app, &token, &[deep(&care, 1, &add_ons)]).await;
    }
    // 201 rows on three lines.
    let each: Vec<Value> = (1..=67).map(|piece| laces(piece, 1)).collect();
    let many = [
        deep(&care, 67, &each),
        deep(&care, 67, &each),
        deep(&care, 67, &each),
    ];
    let page = counter(&app, &kit, &many).await;
    let most = "A sale can have up to 200 add-ons.";
    assert_eq!(says(&page, "lines").as_deref(), Some(most));
    invalid(&app, &token, &many).await;
}

#[laravel::test]
async fn f024_fr012_the_examples_that_the_app_and_the_pages_read_too(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    let examples: Value = serde_json::from_str(include_str!("fixtures/add_ons.json")).unwrap();
    for example in examples["sales"].as_array().unwrap() {
        one_only(&kit, &care.laces, example["one_only"] == true).await;
        if let Some(units) = example["on_hand"].as_i64() {
            let count = json!({ "type": "count", "lines": [{ "item_id": care.laces.id, "counted": units }] });
            stored(&app, &token, "stock", count).await;
        }
        let has = example["has"].as_array().unwrap();
        let of_each = (1..).zip(has.iter().map(|n| n.as_i64().unwrap()));
        let rows = of_each.filter(|(_, n)| *n > 0);
        let rows: Vec<Value> = rows
            .map(|(piece, n)| taken(piece, &care.laces, n, LACES))
            .collect();
        let sale = in_cash(&[deep(&care, has.len() as i64, &rows)]);
        let answer = record(&app, &token, "sale", sale).await.json();
        let refused = match &answer["code"] {
            Value::Null => answer["results"][0]["body"]["code"].clone(),
            code => code.clone(),
        };
        let stored = answer["results"][0]["result"] == "stored";
        assert_eq!(stored, example["refused"].is_null(), "{example} {answer}");
        if !stored {
            assert_eq!(refused, example["refused"], "{example} {answer}");
        }
    }
    assert_checked().await;
}

#[laravel::test]
async fn f024_sc005_units_after_selling_and_voiding_equal_the_record(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    let before = on_hand(&kit, &care.laces).await;
    let mut out = 0;
    let mut sales: Vec<(Sale, i64)> = Vec::new();
    for n in 1..=4_i64 {
        let taken_with: Vec<Value> = (1..=n)
            .map(|piece| taken(piece, &care.laces, piece, LACES))
            .collect();
        let alone = line(&care.laces, n, LACES, &[]);
        total(&app, &token, &[deep(&care, n, &taken_with), alone]).await;
        let units = n * (n + 1) / 2 + n;
        out += units;
        sales.push((last_sale().await, units));
        assert_eq!(on_hand(&kit, &care.laces).await, before - out);
    }
    for (sale, units) in sales.iter().step_by(2) {
        request_void(&app, &kit.pos.owner, &kit.pos, sale, "Wrong shoes").await;
        decide(&app, &kit.pos, &latest_request(sale).await, "approve", "").await;
        out -= units;
        assert_eq!(on_hand(&kit, &care.laces).await, before - out);
    }
    assert_checked().await;
}

#[laravel::test]
async fn f024_fr012_a_package_only_sells_add_ons_of_its_own_offer(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    let picks = [&care.shelf.ariel, &care.shelf.downy];
    let full = fulls(&kit, &care.full, 1, picks);
    let with = with_add_ons(full, &[taken(1, &care.sole, 1, SOLE)]);
    let message = "Sole Unyellowing is no longer offered with Full.";
    turned_down(&app, &token, &[with], "lines.0.add_ons.0.item_id", message).await;
    let lines = SaleLine::query().count().await.unwrap();
    assert_eq!(lines, 0);
}
