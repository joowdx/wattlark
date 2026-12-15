use laravel::prelude::*;

use crate::http::resources::AppCatalogue;
use crate::models::{Shop, User};

pub async fn index(
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Json<AppCatalogue>> {
    let shop = Shop::find_or_fail(user.shop_id.or_abort(403)?).await?;
    Ok(Json(AppCatalogue::load(&shop).await?))
}
