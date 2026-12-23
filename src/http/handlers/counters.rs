//! `GET /shops/{shop}/counter`: where the owner rings up sales. It says where a sale goes, the
//! attendant's open shift or no shift, and lists the owner's own sales today (011 AS1-4).

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::http::resources::{CounterItem, SaleResource};
use crate::models::{Machine, Sale, Shift, Shop, User};
use crate::services::{AuditGate, Clock};
use crate::support::shop_time;

pub async fn show(
    Authenticated(user): Authenticated<User>,
    shop: Shop,
    clock: Inject<dyn Clock>,
    audit: Inject<AuditGate>,
) -> laravel::Result<Page> {
    let open_shift = match Shift::open_in(shop.id).await? {
        Some(shift) => Some(json!({
            "id": shift.id,
            "attendant": shift.attendant().await?,
            "opened_ms": shift.opened_ms,
        })),
        None => None,
    };
    let machines: Vec<_> = Machine::query()
        .filter(Machine::shop_id.eq(shop.id))
        .filter(Machine::active.eq(true))
        .order_by(Machine::name)
        .get()
        .await?
        .into_iter()
        .map(|m| json!({ "id": m.id, "name": m.name, "kind": m.kind }))
        .collect();
    Ok(inertia::render(
        "Counter",
        props! {
            open_shift,
            items => CounterItem::for_shop(&shop).await?,
            machines,
            sales => sales_today(&shop, &user, clock.wall_ms()).await?,
            submit_key => laravel::str::random(32),
            recording_stopped => !audit.ok(),
        },
    ))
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
    let shifts = Shift::query()
        .filter(Shift::id.is_in(rows.iter().filter_map(|s| s.shift_id)))
        .get()
        .await?;
    SaleResource::many(rows, &shifts, user, &shop.currency).await
}
