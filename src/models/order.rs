use laravel::auth::{Access, policy};
use laravel::model::model;
use laravel::str::Uuid;

use crate::models::User;

/// What one sale of a wash, a dry or a tracked service has to do (014, 021). It never changes: what
/// became of it is in its `QueueEntry`s.
#[model]
pub struct Order {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub sale_id: Uuid,
    pub number_id: Uuid,
    /// What the customer and the staff call it by.
    pub number: i64,
}

impl Order {
    pub async fn of_sale(sale: Uuid) -> laravel::Result<Option<Self>> {
        Self::query().filter(Self::sale_id.eq(sale)).first().await
    }
}

/// The owner and everyone of the order's shop work on it.
pub struct OrderPolicy;

#[policy]
impl OrderPolicy {
    pub fn work(user: &User, order: &Order) -> Access {
        if user.is_owner() || (user.is_attendant() && user.shop_id == Some(order.shop_id)) {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
