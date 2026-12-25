//! The 021 fixture: the shop of 018 with the services that ask for something, and photos to sell
//! them with.
#![allow(dead_code, unused_imports)]

#[path = "../f018_common/mod.rs"]
pub mod f018;
pub mod photos;
pub mod shoes;

use app::models::{CatalogueItem, ItemKind};
use f018::f014::Kit;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// What the shop sells beside `kit.pos.wash`, `kit.pos.dry` and the product `kit.pos.detergent`.
pub struct Services {
    pub shoes: CatalogueItem,
    pub ironing: CatalogueItem,
    /// `Fresh pair` at 300: one Shoe cleaning and one Detergent.
    pub package: CatalogueItem,
}

pub async fn services(kit: &Kit) -> Services {
    let shoes = kit.service.clone();
    let ironing = f018::add(kit, "Ironing", ItemKind::Service, 5_000).await;
    let parts = vec![f018::part(&shoes, 1), f018::part(&kit.pos.detergent, 1)];
    let package = f018::package(kit, "Fresh pair", 30_000, parts).await;
    Services {
        shoes,
        ironing,
        package,
    }
}

/// The fingerprint that a sale names a photo by.
pub fn fingerprint(file: &[u8]) -> String {
    app::support::sha256_hex(file)
}

/// `line`, or one part of it, whose first single item was sold with `photos`, each taken `before_ms`
/// before the sale.
pub fn with_photos(line: Value, photos: &[(&[u8], i64)]) -> Value {
    with_photos_of(line, 1, photos)
}

/// `line`, or one part of it, with `photos` more, of its single item number `piece`.
pub fn with_photos_of(mut line: Value, piece: i64, photos: &[(&[u8], i64)]) -> Value {
    if line["photos"].is_null() {
        line["photos"] = json!([]);
    }
    let rows = line["photos"].as_array_mut().unwrap();
    rows.extend(photos.iter().map(|(file, before_ms)| {
        json!({ "piece": piece, "sha256": fingerprint(file), "before_ms": before_ms })
    }));
    line
}

/// `line`, or one part of it, with what the tablet asked for when it was added to the sale.
pub fn asking(mut line: Value, photo: &str, name: &str, tracked: bool) -> Value {
    line["asks_photo"] = json!(photo);
    line["asks_name"] = json!(name);
    line["tracked"] = json!(tracked);
    line
}
