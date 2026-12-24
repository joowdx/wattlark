use laravel::http::StatusCode;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidRequest;
use serde::Serialize;

use crate::actions::enrolments;
use crate::http::requests::phones::StoreEnrolment;
use crate::http::resources::Named;
use crate::models::{IDLE_LIMIT_MS, Shop};
use crate::support::now_ms;

#[derive(Serialize)]
struct Enrolled {
    phone_id: Uuid,
    phone_token: String,
    phone_name: String,
    shop: Named,
    idle_limit_ms: i64,
}

pub async fn store(input: ValidRequest<StoreEnrolment>) -> laravel::Result<Response> {
    let ip = input.request().ip();
    let (phone, token) = enrolments::redeem(&input.code, input.app_version, ip, now_ms()).await?;
    let shop = Shop::find_or_fail(phone.shop_id).await?;
    let body = Enrolled {
        phone_id: phone.id,
        phone_token: token,
        phone_name: phone.name,
        shop: Named {
            id: shop.id,
            name: shop.name,
        },
        idle_limit_ms: IDLE_LIMIT_MS,
    };
    Ok((StatusCode::CREATED, Json(body)).into_response())
}
