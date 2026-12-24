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
