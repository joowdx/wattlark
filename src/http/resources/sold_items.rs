//! What an order was bought with, on the queue of the web and of the app (018 FR-029).

use serde::Serialize;

use crate::models::{ItemKind, SoldItem};

/// One item, by the name it was sold under. Run n of a kind is the nth of that kind in the list.
#[derive(Debug, Serialize)]
pub struct SoldItemResource {
    pub kind: ItemKind,
    pub name: String,
    pub quantity: i64,
    /// The name of the package it was in.
    pub package: Option<String>,
}

impl SoldItemResource {
    pub fn list(sold: &[SoldItem]) -> Vec<Self> {
        sold.iter().map(Self::from).collect()
    }
}

impl From<&SoldItem> for SoldItemResource {
    fn from(sold: &SoldItem) -> Self {
        Self {
            kind: sold.kind,
            name: sold.name.clone(),
            quantity: sold.quantity,
            package: sold.package.clone(),
        }
    }
}
