//! A machine's readings (`GET /shops/{shop}/machines/{machine}/readings`): its last hour as a
//! chart and a list, which the live stream moves on while the machine records.

use std::collections::BTreeMap;

use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::validation::{Validate, ValidationError};

use crate::http::resources::MachineReadingsPage;
use crate::models::{Machine, Shop};
use crate::rules::LocalDate;
use crate::services::Clock;
use crate::services::recorder::Recorder;
use crate::support::shop_time;

/// `?before=YYYY-MM-DD` pages the history to older days.
#[laravel::query]
pub struct ReadingsQuery {
    #[default]
    pub before: String,
}

#[derive(Validate)]
struct HistoryPage {
    #[validate(LocalDate.message("Enter a date as YYYY-MM-DD."))]
    before: Option<String>,
}

pub async fn index(
    shop: Shop,
    machine: Machine,
    clock: Inject<dyn Clock>,
    recorder: Inject<Recorder>,
    Query(query): Query<ReadingsQuery>,
) -> laravel::Result<Page> {
    if machine.shop_id != shop.id {
        laravel::abort!(404);
    }
    let typed = query.before.trim();
    let asked = HistoryPage {
        before: (!typed.is_empty()).then(|| typed.to_owned()),
    };
    let fields: BTreeMap<String, String> = match asked.validate().await {
        Ok(()) => BTreeMap::new(),
        Err(ValidationError::Invalid(invalid)) => invalid
            .errors()
            .iter()
            .filter_map(|(field, messages)| Some((field.clone(), messages.first()?.clone())))
            .collect(),
        Err(ValidationError::Failed(e)) => return Err(e),
    };
    let before = asked.before.as_deref().and_then(shop_time::date);
    let live = recorder.live().snapshot();
    let page = MachineReadingsPage::load(&shop, &machine, &live, before, clock.wall_ms()).await?;
    let status = if fields.is_empty() { 200 } else { 400 };
    let mut props = serde_json::to_value(page)?;
    props["fields"] = serde_json::to_value(fields)?;
    Ok(inertia::render("MachineReadings", props).with_status(status))
}
