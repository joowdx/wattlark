//! Reading a payment code from a picture (015 US1). The page gets what the code says and nothing is
//! stored; the owner confirms it with `payment_methods::store` or `payment_method_codes::update`.

use laravel::inertia;
use laravel::prelude::*;

use crate::actions::payment_codes;
use crate::http::handlers::payment_methods;
use crate::http::requests::payment_codes::StoreCodeReading;
use crate::http::resources::CodeReading;
use crate::models::{PaymentMethod, Shop, User};

pub async fn store(
    _: Authenticated<User>,
    shop: Shop,
    Valid(input): Valid<StoreCodeReading>,
) -> laravel::Result<Redirect> {
    if let Some(id) = input.method_id {
        let method = PaymentMethod::find(id).await?;
        method.filter(|m| m.shop_id == shop.id).or_abort(404)?;
    }
    let picture = input.picture.bytes().await?;
    let reading = payment_codes::read(shop.id, input.method_id, picture).await?;
    inertia::flash("reading", CodeReading::from(&reading))?;
    Ok(redirect!(payment_methods::index, shop.id))
}
