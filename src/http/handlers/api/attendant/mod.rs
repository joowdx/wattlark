//! The attendant app's API (`specs/010-attendant-android-pos/contracts/attendant-api.md`).

pub mod app_offers;
pub mod app_packages;
pub mod catalogue;
pub mod contacts;
pub mod enrolments;
pub mod machine_states;
pub mod me;
pub mod order_numbers;
pub mod payment_methods;
pub mod queue;
pub mod receipt_photos;
pub mod records;
mod refused_steps;
pub mod released_orders;
pub mod resumed_sessions;
pub mod service_photos;
pub mod sessions;
pub mod shifts;
pub mod shop_icons;
pub mod small_photos;
pub mod stock;

use crate::http::resources::{AppSale, SaleResource};
use crate::models::{Sale, Shift, Shop, User};

async fn app_sales(sales: Vec<Sale>, shift: &Shift, user: &User) -> laravel::Result<Vec<AppSale>> {
    let shop = Shop::find_or_fail(shift.shop_id).await?;
    let sales = SaleResource::many(sales, std::slice::from_ref(shift), user, &shop).await?;
    Ok(sales.into_iter().map(AppSale::from).collect())
}
