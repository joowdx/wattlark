use laravel::prelude::*;
use serde::Serialize;

use crate::http::resources::StockRow;
use crate::models::{Shop, User};

#[derive(Serialize)]
pub struct StockList {
    items: Vec<StockRow>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<StockList>> {
    let shop = Shop::find_or_fail(user.shop_id.or_abort(403)?).await?;
    Ok(Json(StockList {
        items: StockRow::active(&shop).await?,
    }))
}
