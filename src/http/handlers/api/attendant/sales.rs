use std::collections::HashMap;

use laravel::http::StatusCode;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidRequest;
use serde::Serialize;

use super::{app_sales, own_shift_or_refuse};
use crate::actions::Made;
use crate::actions::sales::{self, Place};
use crate::http::guards::current_session;
use crate::http::requests::app_shifts::StoreAppSale;
use crate::http::resources::AppSale;
use crate::models::{Sale, StockEntry, User};

/// The sale and the units now on hand of each product it sold (010 AS3-1).
#[derive(Serialize)]
struct Recorded {
    #[serde(flatten)]
    sale: AppSale,
    on_hand: HashMap<Uuid, i64>,
}

/// `201` for a new sale; `200` with the stored sale when the same `submit_key` comes again.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<StoreAppSale>,
) -> laravel::Result<Response> {
    let session = current_session(input.request()).await?;
    let shift = own_shift_or_refuse(&user).await?;
    let repeated = Sale::query()
        .filter(Sale::shop_id.eq(shift.shop_id))
        .filter(Sale::submit_key.eq(input.submit_key.clone()))
        .first()
        .await?
        .is_some();
    let sale = sales::record(
        &user,
        Place::Shift(&shift),
        input.into_parts().0.into(),
        Some(session.phone_id),
        &Made::now(),
    )
    .await?;
    let sale = app_sales(vec![sale], &shift, &user).await?.remove(0);
    let stock = StockEntry::on_hand_all(shift.shop_id).await?;
    let on_hand = sale
        .lines
        .iter()
        .filter(|line| line.item_kind.stocked())
        .map(|line| (line.item_id, stock.get(&line.item_id).copied().unwrap_or(0)))
        .collect();
    let status = if repeated {
        StatusCode::OK
    } else {
        StatusCode::CREATED
    };
    Ok((status, Json(Recorded { sale, on_hand })).into_response())
}
