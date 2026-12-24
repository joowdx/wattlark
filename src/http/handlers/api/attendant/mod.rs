//! The attendant app's API (`specs/010-attendant-android-pos/contracts/attendant-api.md`).

pub mod catalogue;
pub mod contacts;
pub mod enrolments;
pub mod machine_states;
pub mod me;
pub mod records;
pub mod sales;
pub mod sessions;
pub mod shift_closings;
pub mod shifts;
pub mod stock;
pub mod stock_entries;
pub mod void_requests;

use crate::actions::Refusal;
use crate::http::resources::{AppSale, SaleResource};
use crate::models::{Sale, Shift, Shop, User};

/// The shop's open shift when the signed-in attendant opened it; the app sells only into that.
async fn own_shift(user: &User) -> laravel::Result<Option<Shift>> {
    let Some(shop) = user.shop_id else {
        return Ok(None);
    };
    Ok(Shift::open_in(shop)
        .await?
        .filter(|shift| shift.opened_by == user.id))
}

async fn own_shift_or_refuse(user: &User) -> laravel::Result<Shift> {
    own_shift(user)
        .await?
        .ok_or_else(|| Refusal::conflict("no_open_shift", "_form", "Open a shift before selling."))
}

async fn app_sales(sales: Vec<Sale>, shift: &Shift, user: &User) -> laravel::Result<Vec<AppSale>> {
    let shop = Shop::find_or_fail(shift.shop_id).await?;
    let sales =
        SaleResource::many(sales, std::slice::from_ref(shift), user, &shop.currency).await?;
    Ok(sales.into_iter().map(AppSale::from).collect())
}
