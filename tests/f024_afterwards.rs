//! 024 US5: where a sale with add-ons is shown afterwards: the queue, the sale, and Item totals.

use crate::f024_common;

use app::models::{Asks, CatalogueItem, ItemKind, Order, QueueStep, ServicePhotoChange};
use app::services::order_replay::Stage;
use f024_common::f018::f014::f010::f003::last_sale;
use f024_common::f018::f014::f010::f003::queue::Step;
use f024_common::f018::f014::f010::{api_get, refused, stored};
use f024_common::f018::f014::{Kit, stage};
use f024_common::f018::{change, fulls, in_cash, line};
use f024_common::f021::photos::light_photo;
use f024_common::f021::{asking, fingerprint, with_photos_of};
use f024_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// A sale of 2 Deep Cleaning, the first with three Laces, the second with Sole Unyellowing and Rush.
fn two_pairs(care: &Care) -> Value {
    let add_ons = [
        taken(2, &care.sole, 1, SOLE),
        asking(taken(2, &care.rush, 1, RUSH), "no", "no", true),
        taken(1, &care.laces, 3, LACES),
    ];
    let deep = line(&care.deep, 2, DEEP, &[]);
    with_add_ons(asking(deep, "optional", "no", true), &add_ons)
}

/// 2 Full of which the second has Rush Service.
fn full_with_rush(kit: &Kit, care: &Care) -> Value {
    let picks = [&care.shelf.ariel, &care.shelf.downy];
    let full = fulls(kit, &care.full, 2, picks);
    with_add_ons(full, &[taken(2, &care.rush, 1, RUSH)])
}

async fn sell(app: &Application, token: &str, lines: &[Value]) {
    stored(app, token, "sale", in_cash(lines)).await;
}

/// The single item, the name and how many of each add-on in `item`.
fn add_ons(item: &Value) -> Vec<(i64, &str, i64)> {
    let add_ons = item["add_ons"].as_array().map_or(&[][..], Vec::as_slice);
    let one = |a: &Value| (a["piece"].as_i64(), a["quantity"].as_i64());
    let one = |a| {
        let ((piece, quantity), a): (_, &Value) = (one(a), a);
        let name = a["item_name"].as_str().unwrap();
        (piece.unwrap(), name, quantity.unwrap())
    };
    add_ons.iter().map(one).collect()
}

const PAIRS: [(i64, &str, i64); 3] = [
    (1, "Laces", 3),
    (2, "Sole Unyellowing", 1),
    (2, "Rush Service", 1),
];

async fn on_queue(app: &Application, kit: &Kit) -> Value {
    let page = owner_page(app, kit, "/queue").await;
    page.prop("orders").unwrap()[0].clone()
}

async fn on_tablet(app: &Application, token: &str, path: &str) -> Value {
    api_get(app, path, token).await.json()["orders"][0].clone()
}

/// The last sale on the page of its shift.
async fn on_shift(app: &Application, kit: &Kit) -> Value {
    let shift = last_sale().await.shift_id.unwrap();
    let page = app.get(format!("/shifts/{shift}"));
    let page = page.acting_as(&kit.pos.owner).await.assert_inertia();
    page.prop("sales").unwrap()[0].clone()
}

async fn in_shift_tab(app: &Application, token: &str) -> Value {
    api_get(app, "/shifts/current", token).await.json()["sales"][0].clone()
}

/// No field below `value` says an amount.
fn has_no_amount(value: &Value) -> bool {
    match value {
        Value::Object(fields) => fields.iter().all(|(name, v)| {
            !name.contains("price") && !name.contains("total") && has_no_amount(v)
        }),
        Value::Array(all) => all.iter().all(has_no_amount),
        _ => true,
    }
}

#[laravel::test]
async fn f024_as5_1_an_order_has_each_add_on_under_its_single_item(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    let wash = line(&kit.pos.wash, 1, 6_000, &[]);
    sell(&app, &token, &[two_pairs(&care), wash]).await;
    let of_owner = on_queue(&app, &kit).await;
    let of_tablet = on_tablet(&app, &token, "/queue").await;
    for order in [&of_owner, &of_tablet] {
        let items = order["items"].as_array().unwrap();
        let names: Vec<_> = items.iter().map(|i| &i["name"]).collect();
        assert_eq!(names, ["Deep Cleaning", "Wash"], "add-ons are no items");
        assert_eq!(add_ons(&items[0]), PAIRS);
        assert_eq!(add_ons(&items[1]), []);
        assert!(has_no_amount(&order["items"]), "{order}");
        let tracked = |i: usize| items[0]["add_ons"][i]["tracked"].clone();
        assert_eq!([tracked(0), tracked(2)], [json!(false), json!(true)]);
    }
    let laces = &of_owner["items"][0]["add_ons"][0];
    let picture = CatalogueItem::pictures([care.laces.id]).await.unwrap();
    let (icon, colour) = &picture[&care.laces.id];
    assert_eq!(
        (&laces["icon"], &laces["colour"]),
        (&json!(icon), &json!(colour))
    );
    assert_eq!(of_owner["items"][0]["item_id"], json!(care.deep.id));
    for order in [&of_owner, &of_tablet] {
        let laces = &order["items"][0]["add_ons"][0];
        assert_eq!(laces["item_id"], json!(care.laces.id));
    }
    let laces = &of_tablet["items"][0]["add_ons"][0];
    assert_eq!(laces["item_kind"], "product");
}

#[laravel::test]
async fn f024_as5_1_an_add_on_of_a_package_comes_with_its_first_item(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    let rush = asking(taken(2, &care.rush, 1, RUSH), "optional", "no", true);
    let picks = [&care.shelf.ariel, &care.shelf.downy];
    let full = with_add_ons(fulls(&kit, &care.full, 2, picks), &[rush]);
    let photo = light_photo(20, 20);
    let full = with_photos_of(full, 2, &[(&photo, 1_000)]);
    sell(&app, &token, &[full]).await;
    let of_owner = on_queue(&app, &kit).await;
    let of_tablet = on_tablet(&app, &token, "/queue").await;
    for order in [&of_owner, &of_tablet] {
        let items = order["items"].as_array().unwrap();
        assert_eq!(items.len(), 4);
        assert_eq!(add_ons(&items[0]), [(2, "Rush Service", 1)]);
        assert!(items[1..].iter().all(|i| add_ons(i).is_empty()));
        assert!(items.iter().all(|i| i["photos"] == json!([])));
    }
    let package = &of_owner["items"][0]["package"];
    assert_eq!(package["item_id"], json!(care.full.id));
    let of_package = [
        &of_owner["items"][0]["package"]["photos"],
        &of_tablet["items"][0]["package_line"]["photos"],
    ];
    for photos in of_package {
        assert_eq!(photos.as_array().unwrap().len(), 1, "{photos}");
        assert_eq!(photos[0]["piece"], 2);
    }
}

#[laravel::test]
async fn f024_as8_2_the_queue_page_has_what_each_item_offers_now(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    sell(&app, &token, &[two_pairs(&care)]).await;
    reprice(&kit, &care.rush, 12_000).await;
    let page = owner_page(&app, &kit, "/queue").await;
    let deep = named(&page, "items", "Deep Cleaning");
    let offered = deep["add_ons"].as_array().unwrap();
    let rush = json!(care.rush.id);
    assert!(offered.iter().any(|a| a["id"] == rush), "{deep}");
    let rush = named(&page, "items", "Rush Service");
    assert_eq!(rush["price"]["minor"], 12_000);
}

#[laravel::test]
async fn f024_as5_2_every_list_of_orders_names_the_add_ons(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    let mut sale = in_cash(&[two_pairs(&care)]);
    sale["payment"] = json!("later");
    sale["name"] = json!("Mrs. Reyes");
    stored(&app, &token, "sale", sale).await;
    let unpaid = owner_page(&app, &kit, "/unpaid").await;
    let unpaid = unpaid.prop("orders").unwrap()[0].clone();
    assert_eq!(add_ons(&unpaid["items"][0]), PAIRS);

    let sale = last_sale().await;
    let order = Order::of_sale(sale.id).await.unwrap().unwrap();
    let release = Step {
        reason: Some("In a hurry"),
        ..Step::new(QueueStep::Released)
    };
    let owner = kit.pos.owner.id;
    release.save_by(&sale, &order, owner, sale.ts_ms + 1).await;
    let released = owner_page(&app, &kit, "/released").await;
    let released = released.prop("orders").unwrap()[0].clone();
    assert_eq!(add_ons(&released["items"][0]), PAIRS);
    let released = on_tablet(&app, &token, "/released-orders").await;
    assert_eq!(add_ons(&released["items"][0]), PAIRS);
}

#[laravel::test]
async fn f024_as5_3_a_sale_has_each_add_on_with_its_price(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    sell(&app, &token, &[two_pairs(&care)]).await;
    let of_owner = on_shift(&app, &kit).await;
    let line = &of_owner["lines"][0];
    assert_eq!(add_ons(line), PAIRS);
    assert_eq!(line["line_total"]["minor"], 2 * DEEP, "of the line alone");
    let laces = &line["add_ons"][0];
    assert_eq!(laces["unit_price"]["minor"], LACES);
    assert_eq!(laces["total"]["minor"], 3 * LACES);
    let whole = 2 * DEEP + 3 * LACES + SOLE + RUSH;
    assert_eq!(of_owner["total"]["minor"], whole);

    let of_tablet = in_shift_tab(&app, &token).await;
    let line = &of_tablet["lines"][0];
    assert_eq!(add_ons(line), PAIRS);
    let laces = json!({
        "piece": 1,
        "item_id": care.laces.id,
        "item_name": "Laces",
        "variant": null,
        "item_kind": "product",
        "quantity": 3,
        "unit_price_minor": LACES,
    });
    assert_eq!(line["add_ons"][0], laces);
    assert_eq!(of_tablet["total_minor"], whole);
}

#[laravel::test]
async fn f024_as5_3_the_answer_says_what_is_left_of_an_add_on(app: Application) {
    let (_, care, token) = Box::pin(selling(&app)).await;
    let answer = stored(&app, &token, "sale", in_cash(&[two_pairs(&care)])).await;
    let left = &answer["on_hand"][care.laces.id.to_string()];
    assert_eq!(left, &json!(f018::ON_HAND - 3), "{answer}");
}

#[laravel::test]
async fn f024_as5_4_an_old_sale_keeps_its_names_and_prices(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    sell(&app, &token, &[two_pairs(&care)]).await;
    let before = in_shift_tab(&app, &token).await;
    let of_order = on_tablet(&app, &token, "/queue").await;
    reprice(&kit, &care.laces, 9_000).await;
    let renamed = app::actions::catalogue_items::ItemChanges {
        name: Some("Shoe laces".to_owned()),
        ..Default::default()
    };
    change(&kit, &care.laces, renamed).await;
    let retired = app::actions::catalogue_items::ItemChanges {
        active: Some(false),
        ..Default::default()
    };
    change(&kit, &care.sole, retired).await;
    assert_eq!(in_shift_tab(&app, &token).await["lines"], before["lines"]);
    let after = on_tablet(&app, &token, "/queue").await;
    assert_eq!(after["items"], of_order["items"]);
}

struct Row {
    quantity: i64,
    as_add_on: i64,
    amount: i64,
}

impl Row {
    fn all(&self) -> [i64; 3] {
        [self.quantity, self.as_add_on, self.amount]
    }
}

async fn totals(app: &Application, kit: &Kit, view: &str) -> Vec<Value> {
    let page = owner_page(app, kit, &format!("/items{view}")).await;
    page.prop("rows").unwrap().as_array().unwrap().clone()
}

fn row(rows: &[Value], item: &CatalogueItem) -> Row {
    let row = rows.iter().find(|r| r["item_id"] == json!(item.id));
    let row = row.unwrap_or_else(|| panic!("no {}", item.name));
    Row {
        quantity: row["quantity"].as_i64().unwrap(),
        as_add_on: row["as_add_on"].as_i64().unwrap(),
        amount: row["amount"]["minor"].as_i64().unwrap(),
    }
}

#[laravel::test]
async fn f024_as5_5_an_add_on_is_on_its_own_row(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    let laces = line(&care.laces, 2, LACES, &[]);
    sell(&app, &token, &[two_pairs(&care), laces]).await;
    for view in ["", "?view=items"] {
        let rows = totals(&app, &kit, view).await;
        assert_eq!(row(&rows, &care.laces).all(), [5, 3, 5 * LACES], "{view}");
        assert_eq!(row(&rows, &care.rush).all(), [1, 1, RUSH], "{view}");
        assert_eq!(row(&rows, &care.deep).all(), [2, 0, 2 * DEEP], "{view}");
    }
}

#[laravel::test]
async fn f024_as5_6_the_shares_of_a_package_are_without_its_add_on(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    sell(&app, &token, &[full_with_rush(&kit, &care)]).await;
    let rows = totals(&app, &kit, "").await;
    assert_eq!(row(&rows, &care.full).all(), [2, 0, 36_000]);
    assert_eq!(row(&rows, &care.rush).all(), [1, 1, RUSH]);
    let full = rows.iter().find(|r| r["kind"] == json!(ItemKind::Package));
    let items = full.unwrap()["items"].as_array().unwrap();
    assert_eq!(items.len(), 4);
    let shares = items.iter().map(|i| i["amount"]["minor"].as_i64().unwrap());
    assert_eq!(shares.sum::<i64>(), 36_000);
}

/// SC-003: over ten orders of the same three pairs, each with something else, the Queue alone tells
/// which pair has what.
#[laravel::test]
async fn f024_sc003_the_queue_tells_which_single_item_has_what(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    let offered = [
        (&care.water, WATER),
        (&care.sole, SOLE),
        (&care.laces, LACES),
        (&care.rush, RUSH),
    ];
    let mut sold = Vec::new();
    for n in 0..10_usize {
        // Bit k of the pair's number says whether it has the kth add-on.
        let pairs = [n % 16, (n * 7 + 3) % 16, (n * 5 + 9) % 16];
        let of_pair = |(at, has): (usize, usize)| {
            let taken_with = offered.iter().enumerate();
            let taken_with = taken_with.filter(move |(k, _)| has >> k & 1 == 1);
            taken_with.map(move |(_, (item, price))| (at as i64 + 1, *item, *price))
        };
        let all: Vec<_> = pairs.into_iter().enumerate().flat_map(of_pair).collect();
        let add_ons: Vec<_> = all
            .iter()
            .map(|(p, i, price)| taken(*p, i, 1, *price))
            .collect();
        let deep = asking(line(&care.deep, 3, DEEP, &[]), "optional", "no", true);
        sell(&app, &token, &[with_add_ons(deep, &add_ons)]).await;
        let names = all.iter().map(|(p, i, _)| (*p, i.name.clone(), 1_i64));
        sold.push(names.collect::<Vec<_>>());
    }
    let page = owner_page(&app, &kit, "/queue").await;
    let of_owner = page.prop("orders").unwrap().as_array().unwrap().clone();
    let of_tablet = api_get(&app, "/queue", &token).await.json();
    for orders in [&of_owner, of_tablet["orders"].as_array().unwrap()] {
        assert_eq!(orders.len(), 10);
        for order in orders {
            let number = order["number"].as_i64().unwrap() as usize;
            let shown = add_ons(&order["items"][0]).into_iter();
            let shown = shown.map(|(piece, name, n)| (piece, name.to_owned(), n));
            assert_eq!(
                shown.collect::<Vec<_>>(),
                sold[number - 1],
                "order {number}"
            );
        }
    }
}

/// Only the pair whose add-on asks for a photo can get one, until the work starts (R4).
#[laravel::test]
async fn f024_fr018_the_photos_that_an_add_on_asked_for_can_change(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    asks(&kit, &care.deep, Asks::No, Asks::No, false).await;
    asks(&kit, &care.sole, Asks::Required, Asks::No, true).await;
    let sole = asking(taken(2, &care.sole, 1, SOLE), "required", "no", true);
    let deep = asking(line(&care.deep, 2, DEEP, &[]), "no", "no", false);
    let deep = with_add_ons(deep, &[sole]);
    let photo = light_photo(20, 20);
    sell(&app, &token, &[with_photos_of(deep, 2, &[(&photo, 1_000)])]).await;
    assert_eq!(stage(1).await, Stage::ToDo);
    let items = on_queue(&app, &kit).await["items"].clone();
    assert_eq!(items[0]["open_pieces"], json!([2]));
    assert_eq!(items[0]["asks_photo"], "no");
    assert_eq!(items[0]["add_ons"][0]["asks_photo"], "required");

    let order = Order::of_sale(last_sale().await.id).await.unwrap().unwrap();
    let changing = |piece: i64, removes: Option<String>, adds: Option<&[u8]>| {
        let adds = adds.map(|p| json!({ "sha256": fingerprint(p), "before_ms": 1_000 }));
        json!({ "order": { "id": order.id }, "line": 1, "piece": piece, "removes": removes, "adds": adds })
    };
    let more = light_photo(30, 30);
    let of_first = changing(1, None, Some(&more));
    let said = refused(&app, &token, "photos", of_first, "invalid").await;
    assert_eq!(
        said["errors"]["piece"][0],
        "Deep Cleaning 1 does not ask for a photo."
    );
    let last = changing(2, Some(fingerprint(&photo)), None);
    refused(&app, &token, "photos", last, "photo_needed").await;
    let added = changing(2, None, Some(&more));
    stored(&app, &token, "photos", added).await;
    assert_eq!(ServicePhotoChange::query().count().await.unwrap(), 1);
}
