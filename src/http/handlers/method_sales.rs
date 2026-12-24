//! `GET /payment-methods/{payment_method}/sales`: the sales behind one method's total, in a shift, a
//! day without one or a period, voided ones left out (015 AS4-5).

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::requests::payment_methods::MethodSalesFilter;
use crate::http::resources::{MethodRef, MethodSaleResource, MoneyResource};
use crate::models::{PaymentMethod, ShiftMethodTotal, Shop, User};
use crate::services::method_totals::MethodSales;
use crate::services::sales_periods::Within;
use crate::support::Money;

pub async fn index(
    Authenticated(user): Authenticated<User>,
    method: PaymentMethod,
    Query(filters): Query<MethodSalesFilter>,
) -> laravel::Result<Page> {
    let shop = Shop::find(method.shop_id).await?.or_abort(404)?;
    let within = filters.within(&shop).await?.or_abort(404)?;
    let (taken, shifts) = within.taken(&shop).await?;
    let took = MethodSales::of(&method, taken).await?;
    let at_closing = match &within {
        Within::Shift(shift) => ShiftMethodTotal::at_closing(shift, method.id).await?,
        _ => None,
    };
    let attendant = match &within {
        Within::Shift(shift) => Some(shift.opened_by),
        Within::Period { attendant, .. } => *attendant,
        Within::Day { .. } => None,
    };
    let attendant = User::names(attendant).await?.into_values().next();
    let money = |minor: i64| MoneyResource::new(Money(minor), &shop.currency);
    let page = props! {
        method => MethodRef { id: method.id, name: took.name },
        filters,
        attendant,
        total => money(took.total_minor),
        at_closing => at_closing.map(money),
        sales => MethodSaleResource::many(took.taken, &shifts, &user, &shop.currency).await?,
    };
    Ok(inertia::render("PaymentMethods/Sales", page))
}
