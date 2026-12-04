use laravel::str::Uuid;
use serde::Serialize;

use crate::models::Shop;

/// `shop = {id, name, time_zone, gap_threshold_s}` (001 http-api.md).
#[derive(Debug, Serialize)]
pub struct ShopResource {
    pub id: Uuid,
    pub name: String,
    pub time_zone: String,
    pub gap_threshold_s: i64,
}

impl From<Shop> for ShopResource {
    fn from(shop: Shop) -> Self {
        Self {
            id: shop.id,
            name: shop.name,
            time_zone: shop.time_zone,
            gap_threshold_s: shop.gap_threshold_s,
        }
    }
}
