use laravel::http::Created;
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::actions::shops::{self, NewShop, ShopChanges};
use crate::http::resources::ShopResource;
use crate::models::{Shop, User};
use crate::services::Clock;
use crate::services::recorder::Recorder;

#[laravel::input]
#[validate(authenticated)]
pub struct StoreShop {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(required, timezone)]
    pub time_zone: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateShop {
    #[validate(required, max_length(100))]
    pub name: Sometimes<String>,
    #[validate(required, timezone)]
    pub time_zone: Sometimes<String>,
    #[validate(min_value(5), max_value(300))]
    pub gap_threshold_s: Sometimes<i64>,
}

pub async fn index(_: Authenticated<User>) -> laravel::Result<Json<Vec<ShopResource>>> {
    let shops = Shop::query().order_by(Shop::id).get().await?;
    Ok(Json(shops.into_iter().map(Into::into).collect()))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StoreShop>,
) -> laravel::Result<Created<ShopResource>> {
    let new = NewShop {
        name: input.name,
        time_zone: input.time_zone,
    };
    let shop = shops::create(user.id, new, clock.wall_ms()).await?;
    Ok(Created(shop.into()))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    shop: Shop,
    recorder: Inject<Recorder>,
    Valid(input): Valid<UpdateShop>,
) -> laravel::Result<Json<ShopResource>> {
    let changes = ShopChanges {
        name: input.name.present().cloned(),
        time_zone: input.time_zone.present().cloned(),
        gap_threshold_s: input.gap_threshold_s.present().copied(),
    };
    let shop = shops::update(user.id, shop, changes, &recorder).await?;
    Ok(Json(shop.into()))
}
