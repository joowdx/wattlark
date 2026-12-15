use laravel::http::StatusCode;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::stock;
use crate::http::guards::current_session;
use crate::http::requests::stock_entries::StoreStockEntries;
use crate::http::resources::StockSubmission;
use crate::models::{Shop, User};
use crate::support::now_ms;

/// `201` for a new submission, `200` with the stored entries for a repeated `submit_key`.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<StoreStockEntries>,
) -> laravel::Result<Response> {
    let session = current_session(input.request()).await?;
    let shop = Shop::find_or_fail(user.shop_id.or_abort(403)?).await?;
    let new = input.into_parts().0.into();
    let recorded = stock::record(&user, &shop, new, Some(session.phone_id), now_ms()).await?;
    let status = if recorded.repeated {
        StatusCode::OK
    } else {
        StatusCode::CREATED
    };
    let body = StockSubmission::new(shop.id, &recorded.entries).await?;
    Ok((status, Json(body)).into_response())
}
