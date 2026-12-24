use laravel::model::model;
use laravel::str::Uuid;

/// A number given to a tablet before it sells, or to one sale on the web (014 research R8).
#[model]
pub struct OrderNumber {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub number: i64,
    pub phone_id: Option<Uuid>,
    pub given_ms: i64,
}
