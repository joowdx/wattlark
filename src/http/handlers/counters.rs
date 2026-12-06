//! `GET /shops/{shop}/counter`: where a shift opens, sales are rung up and the shift closes
//! (003 US1).

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::http::resources::{SaleResource, ShiftSummary};
use crate::models::{CatalogueItem, Machine, Sale, Shift, Shop, User};
use crate::services::{AuditGate, Clock};
use crate::support::Money;

pub async fn show(
    Authenticated(user): Authenticated<User>,
    shop: Shop,
    clock: Inject<dyn Clock>,
    audit: Inject<AuditGate>,
) -> laravel::Result<Page> {
    own_shop(&user, &shop)?;
    let now_ms = clock.wall_ms();
    let open = Shift::open_in(shop.id).await?;
    let (state, open_shift, sales) = match open {
        None => ("closed", serde_json::Value::Null, Vec::new()),
        Some(shift) if shift.opened_by != user.id => {
            let names = User::names([shift.opened_by]).await?;
            let attendant = names.get(&shift.opened_by).cloned().unwrap_or_default();
            let summary =
                json!({ "id": shift.id, "attendant": attendant, "opened_ms": shift.opened_ms });
            ("other_open", summary, Vec::new())
        }
        Some(shift) => {
            let shifts = [shift];
            let summary = ShiftSummary::many(&shifts, &shop.currency, now_ms).await?;
            let rows = Sale::query()
                .filter(Sale::shift_id.eq(shifts[0].id))
                .order_by(Sale::ts_ms.desc())
                .order_by(Sale::id.desc())
                .get()
                .await?;
            let sales = SaleResource::many(rows, &shifts, &user, &shop.currency).await?;
            ("own_open", serde_json::to_value(&summary[0])?, sales)
        }
    };
    let items: Vec<_> = CatalogueItem::on_sale(shop.id)
        .await?
        .into_iter()
        .map(|(item, price)| {
            json!({
                "id": item.id,
                "name": item.name,
                "kind": item.kind,
                "price": { "minor": price.price_minor, "text": Money(price.price_minor).format(&shop.currency) },
            })
        })
        .collect();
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
            state,
            open_shift,
            items,
            machines,
            sales,
            submit_key => laravel::str::random(32),
            recording_stopped => !audit.ok(),
        },
    ))
}

/// An attendant reaches only their own shop; anything else is not found (003 research R12).
pub fn own_shop(user: &User, shop: &Shop) -> laravel::Result<()> {
    if user.is_attendant() && user.shop_id != Some(shop.id) {
        return Err(laravel::abort(404));
    }
    Ok(())
}
