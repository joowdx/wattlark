use std::collections::HashMap;

use laravel::auth::{Access, policy};
use laravel::model::model;
use laravel::str::Uuid;

use crate::models::{OrderAddition, User};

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
    /// The one that `sale` made.
    pub async fn of_sale(sale: Uuid) -> laravel::Result<Option<Self>> {
        Self::query().filter(Self::sale_id.eq(sale)).first().await
    }

    /// The one that `sale` made or added to (024).
    pub async fn with_sale(sale: Uuid) -> laravel::Result<Option<Self>> {
        match OrderAddition::find(sale).await? {
            Some(addition) => Self::find(addition.order_id).await,
            None => Self::of_sale(sale).await,
        }
    }

    /// By sale, those that `sales` made or added to.
    pub async fn with_sales(
        sales: impl IntoIterator<Item = Uuid>,
    ) -> laravel::Result<HashMap<Uuid, Self>> {
        let sales: Vec<Uuid> = sales.into_iter().collect();
        let added = OrderAddition::of_sales(sales.iter().copied()).await?;
        let orders = Self::query().filter(Self::sale_id.is_in(sales));
        let mut orders = orders.get().await?;
        if !added.is_empty() {
            let more = Self::query().filter(Self::id.is_in(added.iter().map(|a| a.order_id)));
            orders.extend(more.get().await?);
        }
        let of = |a: &OrderAddition| {
            let order = orders.iter().find(|o| o.id == a.order_id)?;
            Some((a.sale_id, order.clone()))
        };
        let mut found: HashMap<Uuid, Self> = added.iter().filter_map(of).collect();
        found.extend(orders.into_iter().map(|o| (o.sale_id, o)));
        Ok(found)
    }

    /// Its sales: the one that made it, then those that added to it.
    pub async fn sales(&self) -> laravel::Result<Vec<Uuid>> {
        let added = OrderAddition::of_orders([self.id]).await?;
        let added = added.into_iter().map(|a| a.sale_id);
        Ok([self.sale_id].into_iter().chain(added).collect())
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
