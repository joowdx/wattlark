use std::collections::HashMap;

use laravel::model::model;
use laravel::str::Uuid;

use crate::models::{Asks, ItemKind, NoPhoto, SaleLine};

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
    /// Its place among all that was taken with the line in that sale, from 1.
    pub place: i64,
    pub item_id: Uuid,
    pub item_name: String,
    pub item_kind: ItemKind,
    /// As in [`SaleLine`].
    pub variant: Option<String>,
    pub quantity: i64,
    pub unit_price_minor: i64,
    #[default]
    pub tracked: bool,
    /// As in [`SaleLine`].
    pub queue_id: Option<Uuid>,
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
        add_ons.sort_by_key(|add_on| (add_on.piece, add_on.place));
        let mut of_line: HashMap<Uuid, Vec<Self>> = HashMap::new();
        for add_on in add_ons {
            of_line.entry(add_on.sale_line_id).or_default().push(add_on);
        }
        of_line
    }

    /// The name of the item that each of the add-ons `ids` was sold with.
    pub async fn with(
        ids: impl IntoIterator<Item = Uuid>,
    ) -> laravel::Result<HashMap<Uuid, String>> {
        let add_ons = Self::query().filter(Self::id.is_in(ids)).get().await?;
        let lines = add_ons.iter().map(|add_on| add_on.sale_line_id);
        let lines = SaleLine::query().filter(SaleLine::id.is_in(lines));
        let lines = lines.get().await?.into_iter();
        let names: HashMap<Uuid, String> = lines.map(|l| (l.id, l.item_name)).collect();
        let named = |a: &Self| Some((a.id, names.get(&a.sale_line_id)?.clone()));
        Ok(add_ons.iter().filter_map(named).collect())
    }

    pub fn total_minor(&self) -> i64 {
        self.quantity * self.unit_price_minor
    }
}
