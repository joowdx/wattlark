use laravel::prelude::*;

use super::app_sales;
use crate::http::guards::current_session;
use crate::http::resources::{AppShift, AppShiftSales};
use crate::models::{Sale, Shift, User};

pub async fn show(
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Json<AppShiftSales>> {
    let phone = current_session(&request).await?.phone_id;
    let shift = Shift::open_of(&user, phone).await?.or_abort(404)?;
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
