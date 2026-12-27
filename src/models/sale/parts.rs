use std::collections::HashMap;

use laravel::model::model;
use laravel::str::Uuid;

use crate::models::{Asks, ItemKind, NoPhoto, SaleLine};

/// What was in the package of a line when it was sold, copied like the line itself (018).
#[model]
pub struct SaleLinePart {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub sale_line_id: Uuid,
    pub part_no: i64,
    pub item_id: Uuid,
    pub item_name: String,
    pub item_kind: ItemKind,
    pub variant: Option<String>,
    /// In one package.
    pub quantity: i64,
    /// The item's own price at the time of the sale.
    pub unit_price_minor: i64,
    /// The name of the choice it was picked in; None for a fixed part.
    pub choice_name: Option<String>,
    #[default]
    pub tracked: bool,
    /// As in [`SaleLine`].
    pub queue_id: Option<Uuid>,
    #[default]
    pub asks_photo: Asks,
    pub no_photo: Option<NoPhoto>,
}

impl SaleLinePart {
    /// `parts` by the line they are of, in their order.
    pub fn by_line(mut parts: Vec<Self>) -> HashMap<Uuid, Vec<Self>> {
        parts.sort_by_key(|p| p.part_no);
        let mut of_line: HashMap<Uuid, Vec<Self>> = HashMap::new();
        for part in parts {
            of_line.entry(part.sale_line_id).or_default().push(part);
        }
        of_line
    }

    /// The parts of every package among `lines`.
    pub async fn of(lines: &[SaleLine]) -> laravel::Result<Vec<Self>> {
        let packages = lines.iter().filter(|l| l.item_kind == ItemKind::Package);
        Self::query()
            .filter(Self::sale_line_id.is_in(packages.map(|l| l.id)))
            .get()
            .await
    }

    /// The name of the package that each of the parts `ids` was sold in.
    pub async fn packages(
        ids: impl IntoIterator<Item = Uuid>,
    ) -> laravel::Result<HashMap<Uuid, String>> {
        let parts = Self::query().filter(Self::id.is_in(ids)).get().await?;
        let lines = SaleLine::query()
            .filter(SaleLine::id.is_in(parts.iter().map(|p| p.sale_line_id)))
            .get()
            .await?;
        let names: HashMap<Uuid, &str> =
            lines.iter().map(|l| (l.id, l.item_name.as_str())).collect();
        let named = |p: &Self| Some((p.id, (*names.get(&p.sale_line_id)?).to_owned()));
        Ok(parts.iter().filter_map(named).collect())
    }
}
