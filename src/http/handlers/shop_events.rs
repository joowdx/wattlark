//! The events list (005 AS4-1 to AS4-3): a `GET` filter form in the shop's local dates, newest
//! first, 100 a page, "Older" carrying `before_id`. A bad date is a 400 with the reason beside
//! its field and the typed values kept.

use std::collections::BTreeMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{Validate, ValidationError};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::json;

use crate::actions::shop_events::{self, PAGE, ShopEventFilter};
use crate::http::resources::EventRow;
use crate::models::{Machine, Plug, Shop};
use crate::rules::{LocalDate, OnOrAfter};
use crate::services::Clock;
use crate::support::shop_time;

type Refused = BTreeMap<String, String>;

/// The filters as typed, kept so the form shows what the address says. Every field is lenient,
/// so a refused date is checked by [`EventDays`] instead of dropped.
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

/// The typed dates and their rules.
#[derive(Validate)]
struct EventDays {
    #[validate(LocalDate.message("Enter a date as YYYY-MM-DD."))]
    from: String,
    #[validate(
        bail,
        LocalDate.message("Enter a date as YYYY-MM-DD."),
        OnOrAfter("from").message("The end date must be on or after the start date."),
    )]
    to: String,
}

impl EventFilters {
    /// What to list, or each refused date's reason by field.
    async fn filter(&self) -> laravel::Result<Result<ShopEventFilter, Refused>> {
        let days = EventDays {
            from: self.from.trim().to_owned(),
            to: self.to.trim().to_owned(),
        };
        match days.validate().await {
            Ok(()) => {}
            Err(ValidationError::Invalid(invalid)) => {
                let refused = invalid
                    .errors()
                    .iter()
                    .filter_map(|(field, messages)| {
                        Some((field.clone(), messages.first()?.clone()))
                    })
                    .collect();
                return Ok(Err(refused));
            }
            Err(ValidationError::Failed(e)) => return Err(e),
        }
        Ok(Ok(ShopEventFilter {
            machine: self.machine_id.trim().parse().ok().filter(|id| *id > 0),
            kind: code(&self.kind),
            cause: code(&self.cause),
            from: shop_time::date(&days.from),
            to: shop_time::date(&days.to),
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
    clock: Inject<dyn Clock>,
    Query(filters): Query<EventFilters>,
) -> laravel::Result<Page> {
    let machines = Machine::query()
        .filter(Machine::shop_id.eq(shop.id))
        .order_by(Machine::id)
        .get()
        .await?;
    let (events, fields) = match filters.filter().await? {
        Ok(filter) => {
            let plugs = Plug::query()
                .filter(Plug::shop_id.eq(shop.id))
                .get()
                .await?;
            let events = shop_events::page(&shop, filter).await?;
            (EventRow::list(events, &machines, &plugs), Refused::new())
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
