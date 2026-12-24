use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::order_numbers;
use crate::http::guards::current_session;
use crate::models::Phone;
use crate::support::now_ms;

/// `POST /order-numbers`: every number this tablet may still give an order (014 research R8).
pub async fn store(request: Request) -> laravel::Result<Json<Value>> {
    let phone = Phone::find_or_fail(current_session(&request).await?.phone_id).await?;
    let numbers = order_numbers::give(&phone, now_ms()).await?;
    Ok(Json(json!({ "numbers": numbers })))
}
