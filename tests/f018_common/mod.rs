//! The 018 fixture: the tablet's shop with all that the packages of the spec are made of. The same
//! shop sells for the owner (`f013::owner_sells_line`) and on a signed-in tablet.
#![allow(dead_code, unused_imports)]

#[path = "../f014_tablet/mod.rs"]
pub mod f014;

use app::actions::catalogue_items::{self, ItemChanges, NewItem};
use app::actions::item_asks::AskedChanges;
use app::actions::package_parts::NewPart;
use app::models::{CatalogueItem, ItemKind, PartSet};
use app::services::Clock;
use app::support::Money;
use f014::Kit;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// The items beside `kit.pos.wash` and `kit.pos.dry`, all of the kit's shop.
pub struct Shelf {
    pub hot_wash: CatalogueItem,
    pub folding: CatalogueItem,
    pub ariel: CatalogueItem,
    pub surf: CatalogueItem,
    pub tide: CatalogueItem,
    pub downy: CatalogueItem,
    pub del: CatalogueItem,
}

/// What the app's clock says, which a test may have set.
async fn now() -> i64 {
    laravel::resolve::<dyn Clock>().await.unwrap().wall_ms()
}

/// Each product starts with this many on the shelf.
pub const ON_HAND: i64 = 50;

pub async fn shelf(kit: &Kit) -> Shelf {
    let item = |name, kind, price| add(kit, name, kind, price);
    Shelf {
        hot_wash: item("Hot wash", ItemKind::Washer, 8_000).await,
        folding: item("Folding", ItemKind::Service, 3_000).await,
        ariel: item("Ariel", ItemKind::Product, 1_500).await,
        surf: item("Surf", ItemKind::Product, 1_000).await,
        tide: item("Tide", ItemKind::Product, 1_800).await,
        downy: item("Downy", ItemKind::Product, 1_200).await,
        del: item("Del", ItemKind::Product, 900).await,
    }
}

pub async fn add(kit: &Kit, name: &str, kind: ItemKind, price: i64) -> CatalogueItem {
    let product = kind.stocked();
    let new = NewItem {
        name: name.to_owned(),
        kind,
        price: Some(Money(price)),
        unit: product.then(|| "sachet".to_owned()),
        opening: product.then_some(ON_HAND),
        low_stock: None,
        icon: None,
        colour: None,
        asked: AskedChanges::default(),
        way: Default::default(),
        add_ons: None,
        uses: None,
        parts: None,
        left_out: None,
        pack: None,
    };
    let (owner, shop) = (kit.pos.owner.id, kit.pos.shop.id);
    let added = catalogue_items::create(owner, shop, new, now().await).await;
    added.unwrap()
}

/// A fixed part.
pub fn part(item: &CatalogueItem, quantity: i64) -> NewPart {
    NewPart {
        name: None,
        quantity,
        items: vec![item.id],
        usual: item.id,
    }
}

/// A choice called `name` of `items`, the first the usual one.
pub fn choice(name: &str, quantity: i64, items: &[&CatalogueItem]) -> NewPart {
    NewPart {
        name: Some(name.to_owned()),
        quantity,
        items: items.iter().map(|item| item.id).collect(),
        usual: items[0].id,
    }
}

/// `Full` at 180: a wash, a dry, a detergent (Ariel or Surf) and a softener (Downy or Del).
pub async fn full(kit: &Kit, shelf: &Shelf) -> CatalogueItem {
    let parts = vec![
        part(&kit.pos.wash, 1),
        part(&kit.pos.dry, 1),
        choice("Detergent", 1, &[&shelf.ariel, &shelf.surf]),
        choice("Softener", 1, &[&shelf.downy, &shelf.del]),
    ];
    package(kit, "Full", 18_000, parts).await
}

/// `quantity` of `full`, each sold with `detergent` and `softener`.
pub fn fulls(kit: &Kit, full: &CatalogueItem, quantity: i64, picks: [&CatalogueItem; 2]) -> Value {
    let [detergent, softener] = picks.map(|item| holds(item, 1));
    let parts = [
        holds(&kit.pos.wash, 1),
        holds(&kit.pos.dry, 1),
        detergent,
        softener,
    ];
    line(full, quantity, 18_000, &parts)
}

/// A package called `name` at `price`, with `parts`.
pub async fn package(kit: &Kit, name: &str, price: i64, parts: Vec<NewPart>) -> CatalogueItem {
    let new = NewItem {
        name: name.to_owned(),
        kind: ItemKind::Package,
        price: Some(Money(price)),
        unit: None,
        opening: None,
        low_stock: None,
        icon: None,
        colour: None,
        asked: AskedChanges::default(),
        way: Default::default(),
        add_ons: None,
        uses: None,
        parts: Some(parts),
        left_out: None,
        pack: None,
    };
    let (owner, shop) = (kit.pos.owner.id, kit.pos.shop.id);
    let added = catalogue_items::create(owner, shop, new, now().await).await;
    added.unwrap()
}

/// `Standard` at 130: one wash and one dry, which cost 110 alone.
pub async fn standard(kit: &Kit) -> CatalogueItem {
    let parts = vec![part(&kit.pos.wash, 1), part(&kit.pos.dry, 1)];
    package(kit, "Standard", 13_000, parts).await
}

/// A line of a sale as it is sent; `parts` are what is in one package.
pub fn line(item: &CatalogueItem, quantity: i64, shown: i64, parts: &[Value]) -> Value {
    let mut line = json!({ "item_id": item.id, "quantity": quantity, "shown_minor": shown });
    if !parts.is_empty() {
        line["parts"] = json!(parts);
    }
    line
}

/// One part of a line of a package.
pub fn holds(item: &CatalogueItem, quantity: i64) -> Value {
    json!({ "item_id": item.id, "quantity": quantity })
}

/// `quantity` of `package` at 130, sold with one wash and one dry in each.
pub fn standards(kit: &Kit, package: &CatalogueItem, quantity: i64) -> Value {
    let parts = [holds(&kit.pos.wash, 1), holds(&kit.pos.dry, 1)];
    line(package, quantity, 13_000, &parts)
}

/// A sale of `lines` in cash.
pub fn in_cash(lines: &[Value]) -> Value {
    json!({ "payment": "cash", "lines": lines })
}

/// The owner saves `changes` on `item` as it is now.
pub async fn change(kit: &Kit, item: &CatalogueItem, changes: ItemChanges) {
    let item = CatalogueItem::find_or_fail(item.id).await.unwrap();
    let saved = catalogue_items::update(kit.pos.owner.id, &item, changes, now().await).await;
    saved.unwrap();
}

/// What is in `package`, the present set first, as items and quantities.
pub async fn sets(package: &CatalogueItem) -> Vec<Vec<(Uuid, i64)>> {
    let mut sets = PartSet::of([package.id]).await.unwrap();
    let sets = sets.remove(&package.id).unwrap_or_default();
    let items = |set: PartSet| {
        let parts = set.parts.iter();
        parts
            .map(|p| (p.usual().unwrap(), p.part.quantity))
            .collect()
    };
    sets.into_iter().map(items).collect()
}
