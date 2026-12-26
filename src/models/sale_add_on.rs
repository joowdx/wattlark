use std::collections::HashMap;

use laravel::model::model;
use laravel::str::Uuid;

use crate::models::{Asks, ItemKind, NoPhoto};

/// What was taken with one single item of a line, copied when it was sold like the line itself (024).
#[model]
pub struct SaleAddOn {
    pub id: Uuid,
    pub shop_id: Uuid,
    /// The sale that has its money.
    pub sale_id: Uuid,
    /// For what was added to an order later, a line of the order's first sale.
    pub sale_line_id: Uuid,
    /// The single item of the line, from 1.
    pub piece: i64,
    pub item_id: Uuid,
    pub item_name: String,
    pub item_kind: ItemKind,
    pub quantity: i64,
    pub unit_price_minor: i64,
    #[default]
    pub tracked: bool,
    #[default]
    pub asks_photo: Asks,
    pub no_photo: Option<NoPhoto>,
}

impl SaleAddOn {
    /// Those whose money is in one of `sales`.
    pub async fn of(sales: impl IntoIterator<Item = Uuid>) -> laravel::Result<Vec<Self>> {
        Self::query().filter(Self::sale_id.is_in(sales)).get().await
    }

    /// `add_ons` by the line they were taken with: by single item, then in the order they were sold.
    pub fn by_line(mut add_ons: Vec<Self>) -> HashMap<Uuid, Vec<Self>> {
        add_ons.sort_by_key(|add_on| (add_on.piece, add_on.id));
        let mut of_line: HashMap<Uuid, Vec<Self>> = HashMap::new();
        for add_on in add_ons {
            of_line.entry(add_on.sale_line_id).or_default().push(add_on);
        }
        of_line
    }

    pub fn total_minor(&self) -> i64 {
        self.quantity * self.unit_price_minor
    }
}
