//! What a sale used beside what it sold (027 US5), as its entries in the stock tell it.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{CatalogueItem, StockEntry, StockType};

#[derive(Clone, Debug, Serialize)]
pub struct SaleUse {
    pub product_id: Uuid,
    pub name: String,
    pub icon: Option<String>,
    pub colour: Option<i64>,
    pub unit: Option<String>,
    pub units: i64,
    /// The name of the item that used it, as it was sold.
    pub by: String,
}

impl SaleUse {
    /// By sale, in the order of the sale; nothing for one that used nothing.
    pub(super) async fn of_sales(sales: &[Uuid]) -> laravel::Result<HashMap<Uuid, Vec<Self>>> {
        let entries = StockEntry::query()
            .filter(StockEntry::sale_id.is_in(sales.iter().copied()))
            .filter(StockEntry::r#type.eq(StockType::Used))
            .order_by(StockEntry::id);
        let entries = entries.get().await?;
        let products = CatalogueItem::query()
            .filter(CatalogueItem::id.is_in(entries.iter().map(|entry| entry.item_id)));
        let products = products.get().await?.into_iter().map(|p| (p.id, p));
        let products: HashMap<Uuid, CatalogueItem> = products.collect();
        let mut of_sale: HashMap<Uuid, Vec<Self>> = HashMap::new();
        for entry in entries {
            let (Some(sale), Some(product)) = (entry.sale_id, products.get(&entry.item_id)) else {
                continue;
            };
            of_sale.entry(sale).or_default().push(Self {
                product_id: product.id,
                name: product.name.clone(),
                icon: product.icon.clone(),
                colour: product.colour,
                unit: product.unit.clone(),
                units: -entry.delta,
                by: entry.used_by_name.unwrap_or_default(),
            });
        }
        Ok(of_sale)
    }
}
