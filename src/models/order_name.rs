use std::collections::HashMap;

use laravel::model::model;
use laravel::str::Uuid;

/// The customer's name of an order. Unlike every other record it changes and is deleted, so it is
/// never copied anywhere else (014 research R9).
#[model]
pub struct OrderName {
    #[key]
    pub order_id: Uuid,
    pub shop_id: Uuid,
    pub name: String,
    /// When the name was given.
    pub ts_ms: i64,
}

impl OrderName {
    /// The names of `orders` that have one.
    pub async fn of(
        orders: impl IntoIterator<Item = Uuid>,
    ) -> laravel::Result<HashMap<Uuid, String>> {
        let names = Self::query()
            .filter(Self::order_id.is_in(orders))
            .get()
            .await?;
        Ok(names.into_iter().map(|n| (n.order_id, n.name)).collect())
    }
}
