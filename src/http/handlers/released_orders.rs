//! The orders given back on one of the shop's days (014 US5).

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::requests::days::Refused;
use crate::http::requests::orders::ReleasedFilter;
use crate::http::resources::{AttendantOption, OrderRow, QueueResource};
use crate::models::{Shop, User};
use crate::services::queue_view::QueueView;
use crate::services::{Clock, order_states};

pub async fn index(
    shop: Shop,
    clock: Inject<dyn Clock>,
    Query(filters): Query<ReleasedFilter>,
) -> laravel::Result<Page> {
    let now_ms = clock.wall_ms();
    let filters = filters.or_today(now_ms, &shop.time_zone)?;
    let people = User::working_in(shop.id).await?;
    let (orders, fields) = match filters.asked(&shop, &people)? {
        Ok(asked) => {
            let mut orders = order_states::released(shop.id, asked.from_ms, asked.to_ms).await?;
            orders.retain(|o| {
                asked
                    .by
                    .is_none_or(|id| o.release().is_some_and(|e| e.user_id == id))
            });
            let view = QueueView::beside(orders);
            (OrderRow::many(&shop, &view).await?, Refused::new())
        }
        Err(refused) => (Vec::new(), refused),
    };
    let status = if fields.is_empty() { 200 } else { 400 };
    let page = props! {
        orders,
        queues => QueueResource::all_of(shop.id).await?,
        people => AttendantOption::many(&people),
        filters,
        fields,
    };
    Ok(inertia::render("Queue/Released", page).with_status(status))
}
