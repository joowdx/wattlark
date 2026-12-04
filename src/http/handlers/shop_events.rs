//! The events list (005 AS4-1 to AS4-3): a `GET` filter form in the shop's local dates, newest
//! first, 100 a page, "Older" carrying `before_id`. A bad date is a 400 with the reason beside
//! its field and the typed values kept.

use std::collections::BTreeMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::json;

use crate::http::resources::EventRow;
use crate::models::{Event, EventFilter, Machine, Plug, Shop};
use crate::services::Clock;
use crate::support::shop_time;

const PAGE: i64 = 100;
const NOT_A_DATE: &str = "Enter a date as YYYY-MM-DD.";
const TO_BEFORE_FROM: &str = "The end date must be on or after the start date.";

type Refused = BTreeMap<&'static str, &'static str>;

/// The filters as typed, kept so the form shows what the address says.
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
    #[validate(min_value(1))]
    pub before_id: Option<i64>,
}

impl EventFilters {
    /// What to list, or each refused date's reason by field.
    fn filter(&self, shop: &Shop) -> laravel::Result<Result<EventFilter, Refused>> {
        let (from, to) = (self.from.trim(), self.to.trim());
        let (from_day, to_day) = (shop_time::date(from), shop_time::date(to));
        let mut refused = Refused::new();
        if !from.is_empty() && from_day.is_none() {
            refused.insert("from", NOT_A_DATE);
        }
        if !to.is_empty() && to_day.is_none() {
            refused.insert("to", NOT_A_DATE);
        }
        if let (Some(f), Some(t)) = (from_day, to_day)
            && t < f
        {
            refused.insert("to", TO_BEFORE_FROM);
        }
        if !refused.is_empty() {
            return Ok(Err(refused));
        }
        let (from_ms, to_ms) = shop_time::local_range_ms(from_day, to_day, &shop.time_zone)?;
        Ok(Ok(EventFilter {
            shop: shop.id,
            machine: self.machine_id.trim().parse().ok().filter(|id| *id > 0),
            plug: None,
            kind: code(&self.kind),
            cause: code(&self.cause),
            from_ms,
            to_ms,
            before_id: self.before_id,
            limit: PAGE,
        }))
    }
}

/// An enum value from its stored name; an unknown name filters nothing.
fn code<T: DeserializeOwned>(text: &str) -> Option<T> {
    serde_json::from_value(text.trim().into()).ok()
}

pub async fn index(
    shop: Shop,
    clock: Inject<dyn Clock>,
    Query(filters): Query<EventFilters>,
) -> laravel::Result<Page> {
    let machines = Machine::query()
        .filter(Machine::shop_id.eq(shop.id))
        .order_by(Machine::id)
        .get()
        .await?;
    let (events, fields) = match filters.filter(&shop)? {
        Ok(filter) => {
            let plugs = Plug::query()
                .filter(Plug::shop_id.eq(shop.id))
                .get()
                .await?;
            let events = EventRow::list(Event::page(filter).await?, &machines, &plugs);
            (events, Refused::new())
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
