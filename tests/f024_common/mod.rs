//! The 024 fixture: the shop of 018 with cleanings for shoes and what can be added to them, on a
//! signed-in tablet and at the Counter.
#![allow(dead_code, unused_imports)]

pub mod additions;
#[path = "../f021_common/mod.rs"]
pub mod f021;
pub mod late;
pub mod owed;

use app::actions::catalogue_items::ItemChanges;
use app::actions::item_asks::AskedChanges;
use app::actions::item_ways::WayChanges;
use app::models::{Asks, CatalogueItem, ItemKind, SoldAs};
pub use f021::f018;
use f021::f018::Shelf;
use f021::f018::f014::f010::f003::ledger::{audit_catalogue, audit_stock};
use f021::f018::f014::{Kit, opening};
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// What the shop sells beside the [`Shelf`].
pub struct Care {
    pub shelf: Shelf,
    pub deep: CatalogueItem,
    pub premium: CatalogueItem,
    /// A wash, a dry, a detergent and a softener.
    pub full: CatalogueItem,
    pub water: CatalogueItem,
    pub sole: CatalogueItem,
    pub laces: CatalogueItem,
    pub rush: CatalogueItem,
}

pub const DEEP: i64 = 29_900;
pub const WATER: i64 = 12_000;
pub const SOLE: i64 = 15_000;
pub const LACES: i64 = 8_000;
pub const RUSH: i64 = 10_000;

pub async fn care(kit: &Kit) -> Care {
    // What the factories made has no entry in the history yet.
    audit_catalogue(&kit.pos.owner, &kit.pos.shop).await;
    audit_stock(&kit.pos.owner, &kit.pos.shop).await;
    let shelf = f018::shelf(kit).await;
    let service = |name, price| f018::add(kit, name, ItemKind::Service, price);
    let care = Care {
        deep: service("Deep Cleaning", DEEP).await,
        premium: service("Premium Cleaning", 49_900).await,
        full: f018::full(kit, &shelf).await,
        water: service("Water Repellent", WATER).await,
        sole: service("Sole Unyellowing", SOLE).await,
        laces: f018::add(kit, "Laces", ItemKind::Product, LACES).await,
        rush: service("Rush Service", RUSH).await,
        shelf,
    };
    for cleaning in [&care.deep, &care.premium] {
        asks(kit, cleaning, Asks::Optional, Asks::No, true).await;
    }
    care
}

/// The kit with Ana's shift open on her tablet, and what the shop offers: every add-on with Deep
/// Cleaning, Rush Service with a wash and Full, and nothing with Premium.
pub async fn selling(app: &Application) -> (Kit, Care, String) {
    let kit = f018::f014::f010::kit().await;
    let token = f018::f014::f010::sign_in(app, "ana").await;
    f018::f014::f010::stored(app, &token, "shift_open", opening()).await;
    let care = care(&kit).await;
    let all = [&care.water, &care.sole, &care.laces, &care.rush];
    offer(&kit, &care.deep, &all).await;
    offer(&kit, &kit.pos.wash, &[&care.rush]).await;
    offer(&kit, &care.full, &[&care.rush]).await;
    (kit, care, token)
}

pub async fn asks(kit: &Kit, item: &CatalogueItem, photo: Asks, name: Asks, tracked: bool) {
    let asked = AskedChanges {
        photo: Some(photo),
        name: Some(name),
        tracked: Some(tracked),
        queue: None,
    };
    let changes = ItemChanges {
        asked,
        ..ItemChanges::default()
    };
    f018::change(kit, item, changes).await;
}

/// `item` offers `add_ons` from now on.
pub async fn offer(kit: &Kit, item: &CatalogueItem, add_ons: &[&CatalogueItem]) {
    let changes = ItemChanges {
        add_ons: Some(add_ons.iter().map(|i| i.id).collect()),
        ..ItemChanges::default()
    };
    f018::change(kit, item, changes).await;
}

pub async fn sold_as(kit: &Kit, item: &CatalogueItem, sold: SoldAs) {
    let way = WayChanges {
        sold: Some(sold),
        one_only: None,
    };
    let changes = ItemChanges {
        way,
        ..ItemChanges::default()
    };
    f018::change(kit, item, changes).await;
}

pub async fn one_only(kit: &Kit, item: &CatalogueItem, one_only: bool) {
    let way = WayChanges {
        sold: None,
        one_only: Some(one_only),
    };
    let changes = ItemChanges {
        way,
        ..ItemChanges::default()
    };
    f018::change(kit, item, changes).await;
}

pub async fn active(kit: &Kit, item: &CatalogueItem, active: bool) {
    let changes = ItemChanges {
        active: Some(active),
        ..ItemChanges::default()
    };
    f018::change(kit, item, changes).await;
}

pub async fn reprice(kit: &Kit, item: &CatalogueItem, price: i64) {
    let changes = ItemChanges {
        price: Some(app::support::Money(price)),
        ..ItemChanges::default()
    };
    f018::change(kit, item, changes).await;
}

/// `quantity` of `item` with single item number `piece`, as it is sent.
pub fn taken(piece: i64, item: &CatalogueItem, quantity: i64, shown: i64) -> Value {
    json!({ "piece": piece, "item_id": item.id, "quantity": quantity, "shown_minor": shown })
}

pub fn with_add_ons(mut line: Value, add_ons: &[Value]) -> Value {
    line["add_ons"] = json!(add_ons);
    line
}

/// The page after the owner saves `body` on `item`, as the form sends it.
pub async fn save(
    app: &Application,
    kit: &Kit,
    item: &CatalogueItem,
    body: Value,
) -> AssertablePage {
    let answer = app
        .patch(format!("/items/{}", item.id))
        .acting_as(&kit.pos.owner)
        .from(&kit.pos.path("/prices"));
    let answer = answer.json(&body).header("accept", "text/html");
    answer.follow_redirects().await.assert_inertia()
}

/// The page after the owner adds an item of `body`.
pub async fn add(app: &Application, kit: &Kit, body: Value) -> AssertablePage {
    let list = kit.pos.path("/prices");
    let answer = app.post(&list).acting_as(&kit.pos.owner).from(&list);
    let answer = answer.json(&body).header("accept", "text/html");
    answer.follow_redirects().await.assert_inertia()
}

/// The first message of `field` on `page`.
pub fn says(page: &AssertablePage, field: &str) -> Option<String> {
    f018::f014::f010::f003::line_error(page, field)
}

pub async fn owner_page(app: &Application, kit: &Kit, path: &str) -> AssertablePage {
    let page = app.get(kit.pos.path(path)).acting_as(&kit.pos.owner);
    page.await.assert_ok().assert_inertia()
}

/// The item called `name` in `prop` of a page.
pub fn named(page: &AssertablePage, prop: &str, name: &str) -> Value {
    let rows = page.prop(prop).unwrap().as_array().unwrap();
    let row = rows.iter().find(|r| r["name"] == name);
    row.unwrap_or_else(|| panic!("no {name}")).clone()
}

/// The row of the item called `name` on Prices.
pub async fn row(app: &Application, kit: &Kit, name: &str) -> Value {
    named(&owner_page(app, kit, "/prices").await, "items", name)
}

/// The item called `name` as the app gets it.
pub async fn in_catalogue(app: &Application, token: &str, name: &str) -> Value {
    let answer = f018::f014::f010::api_get(app, "/catalogue", token).await;
    let answer = answer.json();
    let items = answer["items"].as_array().unwrap();
    let item = items.iter().find(|i| i["name"] == name);
    item.unwrap_or_else(|| panic!("no {name}")).clone()
}

/// What the change history says, newest first.
pub async fn history(app: &Application, kit: &Kit) -> Vec<Value> {
    let page = app.get("/system").acting_as(&kit.pos.owner).await;
    let page = page.assert_inertia();
    page.prop("history").unwrap().as_array().unwrap().clone()
}

pub fn ids(items: &[&CatalogueItem]) -> Value {
    json!(items.iter().map(|i| i.id).collect::<Vec<_>>())
}

/// `items` as who sells an item gets its add-ons, none of them left out for a variant (025).
pub fn offered(items: &[&CatalogueItem]) -> Value {
    let one = |i: &&CatalogueItem| json!({ "id": i.id, "not_for": [] });
    json!(items.iter().map(one).collect::<Vec<_>>())
}

/// Every ledger agrees with the history, and the history with itself.
pub async fn assert_checked() {
    f018::f014::assert_history_agrees().await;
    assert_eq!(app::services::sales_ledger::check().await.unwrap(), None);
    assert_eq!(app::services::stock_ledger::check().await.unwrap(), None);
}
