use laravel::http::StatusCode;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use super::{app_sales, own_shift};
use crate::actions::{Made, shifts};
use crate::http::guards::current_session;
use crate::http::requests::app_shifts::OpenAppShift;
use crate::http::resources::{AppShift, AppShiftSales};
use crate::models::{Sale, User};
use crate::support::Money;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<OpenAppShift>,
) -> laravel::Result<Response> {
    let session = current_session(input.request()).await?;
    let shop = user.shop_id.or_abort(403)?;
    let float = Money(input.float_minor);
    let shift = shifts::open(&user, shop, float, Some(session.phone_id), &Made::now()).await?;
    let body = AppShift::load(shift).await?;
    Ok((StatusCode::CREATED, Json(body)).into_response())
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Json<AppShiftSales>> {
    let shift = own_shift(&user).await?.or_abort(404)?;
    let sales = Sale::query()
        .filter(Sale::shift_id.eq(shift.id))
        .order_by(Sale::ts_ms.desc())
        .get()
        .await?;
    let sales = app_sales(sales, &shift, &user).await?;
    Ok(Json(AppShiftSales {
        shift: AppShift::load(shift).await?,
        sales,
    }))
}
