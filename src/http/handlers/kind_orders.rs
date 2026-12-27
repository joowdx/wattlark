//! The order of the kinds on Sale, on the Counter and in Prices (028 US6).

use laravel::inertia;
use laravel::prelude::*;

use super::catalogue_items;
use crate::actions::kind_order;
use crate::http::requests::queues::UpdateKindOrder;
use crate::models::{Shop, User};

pub async fn update(
    Authenticated(owner): Authenticated<User>,
    shop: Shop,
    Valid(input): Valid<UpdateKindOrder>,
) -> laravel::Result<Redirect> {
    kind_order::save(owner.id, &shop, &input.kinds).await?;
    inertia::flash("success", "Order saved.")?;
    Ok(redirect!(catalogue_items::index, shop.id))
}
