use laravel::prelude::*;

use crate::http::resources::AppPaymentMethods;
use crate::models::{Shop, User};

pub async fn index(
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Json<AppPaymentMethods>> {
    let shop = Shop::find_or_fail(user.shop_id.or_abort(403)?).await?;
    Ok(Json(AppPaymentMethods::load(&shop).await?))
}
