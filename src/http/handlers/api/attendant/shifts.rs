use laravel::prelude::*;

use super::{app_sales, own_shift};
use crate::http::resources::{AppShift, AppShiftSales};
use crate::models::{Sale, User};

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
