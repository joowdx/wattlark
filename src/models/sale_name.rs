use std::collections::HashMap;

use laravel::model::model;
use laravel::str::Uuid;

/// The customer's name of a sale. Unlike every other record it is deleted, and changes with the
/// order of the sale, so it is never copied anywhere else (014 research R9).
#[model]
pub struct SaleName {
    #[key]
    pub sale_id: Uuid,
    pub shop_id: Uuid,
    pub name: String,
    /// When the name was given.
    pub ts_ms: i64,
}

impl SaleName {
    /// The names of `sales` that have one.
    pub async fn of(
        sales: impl IntoIterator<Item = Uuid>,
    ) -> laravel::Result<HashMap<Uuid, String>> {
        let names = Self::query()
            .filter(Self::sale_id.is_in(sales))
            .get()
            .await?;
        Ok(names.into_iter().map(|n| (n.sale_id, n.name)).collect())
    }
}
