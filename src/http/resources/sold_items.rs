//! What an order was bought with, on the queue of the web and of the app (018 FR-029).

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{ItemKind, SoldItem};

/// One item, by the name it was sold under. Run n of a kind is the nth of that kind in the list.
#[derive(Debug, Serialize)]
pub struct SoldItemResource {
    pub kind: ItemKind,
    pub name: String,
    /// The item's picture as it is now; None for a washer or dryer item.
    pub icon: Option<String>,
    pub colour: Option<i64>,
    pub quantity: i64,
    pub package: Option<SoldPackageResource>,
}

/// The package that an item was in.
#[derive(Debug, Serialize)]
pub struct SoldPackageResource {
    /// Tells two lines of one package apart.
    pub line_no: i64,
    pub name: String,
    pub icon: Option<String>,
    pub colour: Option<i64>,
    pub quantity: i64,
}

/// The app has its pictures from the price list.
#[derive(Debug, Serialize)]
pub struct AppSoldItem {
    pub item_id: Uuid,
    pub kind: ItemKind,
    pub name: String,
    pub quantity: i64,
    /// The name of the package it was in.
    pub package: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub package_line: Option<AppPackageLine>,
}

/// The line of the sale that a package was.
#[derive(Debug, Serialize)]
pub struct AppPackageLine {
    pub line_no: i64,
    pub item_id: Uuid,
    pub quantity: i64,
}

impl SoldItemResource {
    /// `pictures` as `CatalogueItem::pictures` gives them.
    pub fn list(sold: &[SoldItem], pictures: &HashMap<Uuid, (String, i64)>) -> Vec<Self> {
        let picture = |item: &Uuid| pictures.get(item).cloned().unzip();
        let sold = sold.iter().map(|sold| {
            let (icon, colour) = picture(&sold.item_id);
            let package = sold.package.as_ref().map(|package| {
                let (icon, colour) = picture(&package.item_id);
                SoldPackageResource {
                    line_no: package.line_no,
                    name: package.name.clone(),
                    icon,
                    colour,
                    quantity: package.quantity,
                }
            });
            Self {
                kind: sold.kind,
                name: sold.name.clone(),
                icon,
                colour,
                quantity: sold.quantity,
                package,
            }
        });
        sold.collect()
    }
}

impl AppSoldItem {
    pub fn list(sold: &[SoldItem]) -> Vec<Self> {
        sold.iter().map(Self::from).collect()
    }
}

impl From<&SoldItem> for AppSoldItem {
    fn from(sold: &SoldItem) -> Self {
        Self {
            item_id: sold.item_id,
            kind: sold.kind,
            name: sold.name.clone(),
            quantity: sold.quantity,
            package: sold.package.as_ref().map(|p| p.name.clone()),
            package_line: sold.package.as_ref().map(|p| AppPackageLine {
                line_no: p.line_no,
                item_id: p.item_id,
                quantity: p.quantity,
            }),
        }
    }
}
