//! The 025 fixture: the shop of 024 with items that get variants: Linen Spray by size, Wire by
//! colour and length with one combination off, Shoe Cleaning by type and colour, and Laundry Bag,
//! which was sold already.
#![allow(dead_code, unused_imports)]

#[path = "../f024_common/mod.rs"]
pub mod f024;

use app::models::{Asks, CatalogueItem, Families, ItemKind};
pub use f024::f018;
pub use f024::f018::f014::Kit;
pub use f024::f018::f014::f010::f003;
use f024::{Care, f021};
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

pub const SMALL: i64 = 12_000;
pub const LARGE: i64 = 20_000;

/// The items before they have variants.
pub struct Plain {
    pub care: Care,
    /// 8 on the shelf.
    pub spray: CatalogueItem,
    pub wire: CatalogueItem,
    /// Asks for a photo, and offers Water Repellent, Laces and Rush Service.
    pub shoes: CatalogueItem,
    /// 14 on the shelf, of which 3 are sold.
    pub bag: CatalogueItem,
}

/// The kit with Ana's shift open on her tablet.
pub async fn plain(app: &Application) -> (Kit, Plain, String) {
    let (kit, care, token) = f024::selling(app).await;
    let service = |name, price| f018::add(&kit, name, ItemKind::Service, price);
    let shoes = service("Shoe Cleaning", 29_900).await;
    let spray = product(app, &kit, "Linen Spray", SMALL, 8).await;
    let wire = product(app, &kit, "Wire", 4_500, 10).await;
    let bag = product(app, &kit, "Laundry Bag", 6_000, 14).await;
    f024::asks(&kit, &shoes, Asks::Optional, Asks::No, true).await;
    f024::offer(&kit, &shoes, &[&care.water, &care.laces, &care.rush]).await;
    sell(app, &token, &[f018::line(&bag, 3, 6_000, &[])]).await;
    let plain = Plain {
        care,
        spray,
        wire,
        shoes,
        bag,
    };
    (kit, plain, token)
}

/// The same, with variants: two sizes of the spray at 120 and 200 with 8 and 3 bottles; three
/// wires, as Red is not sold in 10 m; Deep and Premium shoes, Colored or White.
pub async fn varied(app: &Application) -> (Kit, Plain, String) {
    let (kit, plain, token) = plain(app).await;
    by_size(app, &kit, &plain.spray).await;
    by_colour_and_length(app, &kit, &plain.wire).await;
    by_type_and_colour(app, &kit, &plain.shoes).await;
    (kit, plain, token)
}

pub async fn by_size(app: &Application, kit: &Kit, spray: &CatalogueItem) {
    let mut large = on(&[2], LARGE);
    large["opening"] = json!(3);
    let sizes = [option("Size", &["100 ml", "200 ml"])];
    let body = variants(&sizes, &[on(&[1], SMALL), large], &[Some(1)]);
    assert_saved(&put(app, kit, spray, body).await);
}

pub async fn by_colour_and_length(app: &Application, kit: &Kit, wire: &CatalogueItem) {
    let options = [
        option("Colour", &["Red", "Black"]),
        option("Length", &["5 m", "10 m"]),
    ];
    let mut long = on(&[2, 2], 8_000);
    long["opening"] = json!(6);
    let rows = [on(&[1, 1], 4_500), off(&[1, 2]), on(&[2, 1], 4_500), long];
    let body = variants(&options, &rows, &[Some(1), Some(1)]);
    assert_saved(&put(app, kit, wire, body).await);
}

pub async fn by_type_and_colour(app: &Application, kit: &Kit, shoes: &CatalogueItem) {
    let options = [
        option("Type", &["Deep", "Premium"]),
        option("Colour", &["Colored", "White"]),
    ];
    let rows = [
        on(&[1, 1], 29_900),
        on(&[1, 2], 34_900),
        on(&[2, 1], 49_900),
        on(&[2, 2], 54_900),
    ];
    let body = variants(&options, &rows, &[Some(1), Some(1)]);
    assert_saved(&put(app, kit, shoes, body).await);
}

/// A product with `on_hand` units on the shelf.
pub async fn product(
    app: &Application,
    kit: &Kit,
    name: &str,
    price: i64,
    on_hand: i64,
) -> CatalogueItem {
    let price = format!("{}.{:02}", price / 100, price % 100);
    let body = json!({
        "name": name, "kind": "product", "price": price, "unit": "piece", "opening": on_hand,
    });
    assert_saved(&f024::add(app, kit, body).await);
    item(kit, name).await
}

pub fn option(name: &str, values: &[&str]) -> Value {
    let values: Vec<Value> = values.iter().map(|v| json!({ "name": v })).collect();
    json!({ "name": name, "values": values })
}

/// A variant that is on, with one value of each option by its place from 1.
pub fn on(values: &[usize], price_minor: i64) -> Value {
    json!({ "values": values, "on": true, "price_minor": price_minor })
}

pub fn off(values: &[usize]) -> Value {
    json!({ "values": values, "on": false })
}

/// The body that gives an item these variants; `present` says which it has been.
pub fn variants(options: &[Value], rows: &[Value], present: &[Option<usize>]) -> Value {
    json!({ "variants": { "options": options, "variants": rows, "present": present } })
}

/// Prices after the owner saves `body` for the whole of `item`.
pub async fn put(
    app: &Application,
    kit: &Kit,
    item: &CatalogueItem,
    body: Value,
) -> AssertablePage {
    let answer = app
        .put(format!("/items/{}/variants", item.id))
        .acting_as(&kit.pos.owner)
        .from(&kit.pos.path("/prices"));
    let answer = answer.json(&body).header("accept", "text/html");
    answer.follow_redirects().await.assert_inertia()
}

pub fn errors(page: &AssertablePage) -> Value {
    page.prop("errors").cloned().unwrap_or(json!({}))
}

pub fn assert_saved(page: &AssertablePage) {
    let errors = errors(page);
    let none = errors.as_object().is_none_or(serde_json::Map::is_empty);
    assert!(none, "{errors}");
}

/// The row called `name` that is not dropped, as it is stored now.
pub async fn item(kit: &Kit, name: &str) -> CatalogueItem {
    let named = CatalogueItem::query()
        .filter(CatalogueItem::listed(kit.pos.shop.id))
        .filter(CatalogueItem::name.eq(name.to_owned()));
    let named = named.first().await.unwrap();
    named.unwrap_or_else(|| panic!("no {name}"))
}

/// What the form of the item that `item` is a variant of sends when nothing was changed.
pub async fn as_now(kit: &Kit, item: &CatalogueItem) -> Value {
    let families = Families::of(kit.pos.shop.id).await.unwrap();
    let family = families.family(item).expect("an item with variants");
    let rows = CatalogueItem::query()
        .filter(CatalogueItem::listed(kit.pos.shop.id))
        .filter(CatalogueItem::family_id.eq(family.item.id));
    let mut rows = rows.get().await.unwrap();
    rows.sort_by_cached_key(|row| families.place(row));
    let mut sent = Vec::new();
    for row in rows {
        let values = families.values(row.id).iter().zip(&family.options);
        let place = |(id, option): (&_, &app::models::FamilyOption)| {
            1 + option.values.iter().position(|v| v.id == *id).unwrap()
        };
        let values: Vec<usize> = values.map(place).collect();
        // What is Not sold can have none (027).
        let price = row.current_price().await.unwrap().map(|p| p.price_minor);
        sent.push(json!({
            "values": values, "on": row.active, "price_minor": price, "low_stock": row.low_stock,
        }));
    }
    let options: Vec<Value> = family
        .options
        .iter()
        .map(|option| {
            let values = option.values.iter();
            let values = values.map(|v| json!({ "id": v.id, "name": v.name }));
            json!({
                "id": option.option.id, "name": option.option.name,
                "values": values.collect::<Vec<_>>(),
            })
        })
        .collect();
    variants(&options, &sent, &[])
}

/// The sale in cash of `lines`, made on the tablet of `token` and stored.
pub async fn sell(app: &Application, token: &str, lines: &[Value]) -> Value {
    f018::f014::f010::stored(app, token, "sale", f018::in_cash(lines)).await
}

/// Shoe Cleaning as it is, with Water Repellent not for Premium.
pub async fn water_not_for_premium(app: &Application, kit: &Kit, plain: &Plain) {
    let shoes = item(kit, "Shoe Cleaning, Deep, Colored").await;
    let mut body = as_now(kit, &shoes).await;
    body["add_ons"] = f024::ids(&[&plain.care.water, &plain.care.laces, &plain.care.rush]);
    body["variants"]["not_for"] =
        json!([{ "add_on": plain.care.water.id, "option": 1, "value": 2 }]);
    assert_saved(&put(app, kit, &shoes, body).await);
}

pub async fn on_hand(kit: &Kit, item: &CatalogueItem) -> i64 {
    let all = app::models::StockEntry::on_hand_all(kit.pos.shop.id).await;
    all.unwrap()[&item.id]
}
