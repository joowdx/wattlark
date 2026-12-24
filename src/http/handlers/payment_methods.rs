//! The payment methods of a shop besides cash (015 US1, US5, US6, US9): list, add, change and
//! delete one.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::payment_methods;
use crate::http::requests::payment_methods::{StorePaymentMethod, UpdatePaymentMethod};
use crate::http::resources::PaymentMethodRow;
use crate::models::{PaymentMethod, Shop, User};
use crate::services::Clock;

pub async fn index(_: Authenticated<User>, shop: Shop) -> laravel::Result<Page> {
    Ok(inertia::render(
        "PaymentMethods/Index",
        props! { methods => PaymentMethodRow::for_shop(&shop).await? },
    ))
}

pub async fn store(
    Authenticated(owner): Authenticated<User>,
    shop: Shop,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StorePaymentMethod>,
) -> laravel::Result<Redirect> {
    let added = payment_methods::create(owner.id, shop.id, input.into(), clock.wall_ms()).await?;
    inertia::flash("success", format!("{} added.", added.name))?;
    if added.code_id.is_some() {
        inertia::flash("try_code", added.method_id)?;
    }
    Ok(redirect!(index, shop.id))
}

pub async fn update(
    Authenticated(owner): Authenticated<User>,
    payment_method: PaymentMethod,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<UpdatePaymentMethod>,
) -> laravel::Result<Redirect> {
    let changes = input.changes();
    let saved =
        payment_methods::update(owner.id, &payment_method, changes, clock.wall_ms()).await?;
    inertia::flash("success", format!("{} saved.", saved.name))?;
    Ok(redirect!(index, payment_method.shop_id))
}

pub async fn destroy(
    Authenticated(owner): Authenticated<User>,
    payment_method: PaymentMethod,
    clock: Inject<dyn Clock>,
) -> laravel::Result<Redirect> {
    let deleted = payment_methods::delete(owner.id, &payment_method, clock.wall_ms()).await?;
    inertia::flash("success", format!("{} deleted.", deleted.name))?;
    Ok(redirect!(index, payment_method.shop_id))
}
