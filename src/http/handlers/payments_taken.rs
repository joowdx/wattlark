//! Every payment of a shop, on the page Payments (026 US1).

use std::sync::Arc;

use laravel::inertia::{self, Page, props};
use laravel::pagination::CursorPaginator;
use laravel::prelude::*;

use crate::http::requests::days::Refused;
use crate::http::requests::payments_taken::PaymentsFilter;
use crate::http::resources::{MethodRef, PaymentResource, PaymentTotalsResource, WithinResource};
use crate::models::{Shop, User};
use crate::services::Clock;
use crate::services::payment_list::{MethodNames, Of, PaidBy, PaymentList};
use crate::services::payment_rows::{PaymentRow, newest_first};
use crate::support::shop_time;

/// How many come at once while scrolling.
const PAGE: u64 = 50;

pub async fn index(
    Authenticated(user): Authenticated<User>,
    shop: Shop,
    clock: Inject<dyn Clock>,
    Query(filters): Query<PaymentsFilter>,
) -> laravel::Result<Page> {
    let names = MethodNames::load(shop.id).await?;
    let paid_by = filters.paid_by().ok().or_abort(404)?;
    if let Some(PaidBy::Method(method)) = paid_by {
        names.has(method).then_some(()).or_abort(404)?;
    }
    let today = shop_time::today(clock.wall_ms(), &shop.time_zone)?;
    let (of, fields) = match filters.of(&shop, today).await?.or_abort(404)? {
        Ok(of) => (of, Refused::new()),
        Err(refused) => (Of::Nothing, refused),
    };
    let list = PaymentList::of(&shop, &of, paid_by, filters.show()).await?;
    let within = WithinResource::new(&of, paid_by, filters.show(), &shop.currency).await?;
    let status = if fields.is_empty() { 200 } else { 400 };

    let shown = Arc::new((list, names, shop));
    let (summed, offered) = (shown.clone(), shown.clone());
    let page = props! {
        payments => inertia::scroll_with(async move || {
            let (list, _, shop) = &*shown;
            taken(list, shop, &user).await
        }),
        totals => inertia::lazy(async move || {
            let (list, names, shop) = &*summed;
            PaymentTotalsResource::of(list, names, &shop.currency).await
        }),
        methods => inertia::lazy(async move || {
            let (list, names, _) = &*offered;
            MethodRef::used(list, names).await
        }),
        filters,
        fields,
        within,
    };
    Ok(inertia::render("Payments/Index", page).with_status(status))
}

/// The next ones of `list`, the newest first.
async fn taken(
    list: &PaymentList,
    shop: &Shop,
    viewer: &User,
) -> laravel::Result<CursorPaginator<Option<PaymentResource>>> {
    let page = newest_first(list.shown())
        .cursor_paginate::<PaymentRow>(PAGE)
        .await?;
    let rows = page.items().to_vec();
    let rows = PaymentResource::many(rows, &list.rows, viewer, shop).await?;
    let mut rows = rows.into_iter();
    Ok(page.map(|_| rows.next()))
}
