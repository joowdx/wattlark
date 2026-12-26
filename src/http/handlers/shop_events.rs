//! The events list (005 AS4-1 to AS4-3): a `GET` filter form in the shop's local dates, newest
//! first, 100 a page, "Older" carrying `before_id`. A bad date is a 400 with the reason beside
//! its field and the typed values kept.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::json;

use crate::actions::shop_events::{self, PAGE, ShopEventFilter};
use crate::http::requests::days::{Refused, local_days};
use crate::http::resources::{EventPlaces, EventRow};
use crate::models::{Machine, Meter, Shop};
use crate::services::{Clock, Drivers};

/// The filters as typed, kept so the form shows what the address says. Every field is lenient,
/// so a refused date is checked by [`local_days`] instead of dropped.
#[laravel::query]
#[derive(Serialize)]
pub struct EventFilters {
    #[default]
    pub machine_id: String,
    #[default]
    pub kind: String,
    #[default]
    pub cause: String,
    #[default]
    pub from: String,
    #[default]
    pub to: String,
    #[serde(skip_serializing)]
    pub before_id: Option<Uuid>,
}

impl EventFilters {
    /// What to list, or each refused date's reason by field.
    async fn filter(&self) -> laravel::Result<Result<ShopEventFilter, Refused>> {
        Ok(local_days(&self.from, &self.to)
            .await?
            .map(|(from, to)| ShopEventFilter {
                machine: self.machine_id.trim().parse().ok(),
                kind: code(&self.kind),
                cause: code(&self.cause),
                from,
                to,
                before_id: self.before_id,
            }))
    }
}

/// An enum value from its stored name; an unknown name filters nothing.
fn code<T: DeserializeOwned>(text: &str) -> Option<T> {
    serde_json::from_value(text.trim().into()).ok()
}

pub async fn index(
    shop: Shop,
    drivers: Inject<Drivers>,
    clock: Inject<dyn Clock>,
    Query(filters): Query<EventFilters>,
) -> laravel::Result<Page> {
    let machines = Machine::listed(shop.id).await?;
    let (events, fields) = match filters.filter().await? {
        Ok(filter) => {
            let meters = Meter::query()
                .filter(Meter::shop_id.eq(shop.id))
                .get()
                .await?;
            let events = shop_events::page(&shop, filter).await?;
            let places = EventPlaces::load(shop.id, &machines, &meters, &drivers).await?;
            (EventRow::list(events, &places), Refused::new())
        }
        Err(refused) => (Vec::new(), refused),
    };
    let older_before_id = match events.last() {
        Some(last) if events.len() as i64 == PAGE => Some(last.id),
        _ => None,
    };
    let status = if fields.is_empty() { 200 } else { 400 };
    let machines: Vec<_> = machines
        .iter()
        .map(|m| json!({ "id": m.id, "name": m.name }))
        .collect();
    let page = inertia::render(
        "Events",
        props! {
            events,
            filters,
            fields,
            machines,
            older_before_id,
            newest => filters.before_id.is_some(),
            time_zone => shop.time_zone,
            server_now_ms => clock.wall_ms(),
        },
    );
    Ok(page.with_status(status))
}
