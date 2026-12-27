//! `GET /shops/{shop}/counter`: where the owner rings up sales. It says where a sale goes, the
//! attendant's open shift or no shift, and lists the owner's own sales today (011 AS1-4).

use std::collections::BTreeSet;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::resources::{CounterItem, SaleResource, Till};
use crate::models::{Sale, SaleName, Shift, Shop, User};
use crate::services::{AuditGate, Clock, order_states, shift_places};
use crate::support::{pictures, shop_time};

pub async fn show(
    Authenticated(user): Authenticated<User>,
    shop: Shop,
    clock: Inject<dyn Clock>,
    audit: Inject<AuditGate>,
) -> laravel::Result<Page> {
    let Till {
        open_shift,
        methods,
    } = Till::of(&shop).await?;
    let (items, families) = CounterItem::for_shop(&shop).await?;
    Ok(inertia::render(
        "Counter",
        props! {
            open_shift,
            items,
            families,
            methods,
            kinds => shop.kinds(),
            sales => sales_today(&shop, &user, clock.wall_ms()).await?,
            order_names => names_in_queue(&shop).await?,
            photo_limit => pictures::Limit::default(),
            submit_key => laravel::str::random(32),
            recording_stopped => !audit.ok(),
        },
    ))
}

/// The customers' names of the orders in the queue, so that a second order of one is typed the same.
async fn names_in_queue(shop: &Shop) -> laravel::Result<BTreeSet<String>> {
    let orders = order_states::in_queue(shop.id).await?;
    let names = SaleName::of(orders.iter().map(|o| o.sale.id)).await?;
    Ok(names.into_values().collect())
}

/// `user`'s own sales since the shop's midnight, newest first.
async fn sales_today(shop: &Shop, user: &User, now_ms: i64) -> laravel::Result<Vec<SaleResource>> {
    let rows = Sale::query()
        .filter(Sale::shop_id.eq(shop.id))
        .filter(Sale::recorded_by.eq(user.id))
        .filter(Sale::ts_ms.ge(shop_time::day_start_ms(now_ms, &shop.time_zone)?))
        .order_by(Sale::ts_ms.desc())
        .order_by(Sale::id.desc())
        .get()
        .await?;
    let placed = shift_places::place(rows, &[]).await?.into_iter();
    let rows: Vec<Sale> = placed.map(|p| p.sale).collect();
    let shifts = Shift::query()
        .filter(Shift::id.is_in(rows.iter().filter_map(|s| s.shift_id)))
        .get()
        .await?;
    SaleResource::many(rows, &shifts, user, shop).await
}
