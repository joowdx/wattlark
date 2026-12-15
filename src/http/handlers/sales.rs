//! `POST /shifts/{shift}/sales`: record a sale into an open shift (003 AS1-2 to AS1-4, AS1-8).

use laravel::inertia;
use laravel::prelude::*;

use crate::actions::sales;
use crate::http::handlers::counters;
use crate::http::requests::sales::StoreSale;
use crate::models::{Shift, Shop, User};
use crate::services::Clock;
use crate::support::Money;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    shift: Shift,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StoreSale>,
) -> laravel::Result<Redirect> {
    let sale = sales::record(&user, &shift, input.into(), None, clock.wall_ms()).await?;
    let shop = Shop::find(shift.shop_id).await?.or_abort(404)?;
    let total = Money(sale.total_minor).format(&shop.currency);
    inertia::flash("success", format!("Recorded {total}."))?;
    Ok(redirect!(counters::show, shift.shop_id))
}
