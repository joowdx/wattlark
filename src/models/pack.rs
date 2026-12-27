//! What a product comes in, such as a jug of 4,000 ml (027 research R8). Units are what is stored
//! everywhere; a pack is only for typing and showing them.

use serde::Serialize;

use crate::models::CatalogueItem;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Pack {
    pub name: String,
    /// How many units one holds.
    pub units: i64,
}

impl CatalogueItem {
    pub fn pack(&self) -> Option<Pack> {
        Some(Pack {
            name: self.pack_name.clone()?,
            units: self.pack_units?,
        })
    }
}
