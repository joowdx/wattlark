//! A machine's readings (`GET /shops/{shop}/machines/{machine}/readings`): a window of them as a
//! chart and a list (005, 008), and the machine's cycle history.

use std::collections::BTreeMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{Validate, ValidationError};

use crate::http::resources::{Asked, CycleHistory, MachineReadingsPage};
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
    let now_ms = clock.wall_ms();
    let live = recorder.live().snapshot();
    let page = MachineReadingsPage::load(&shop, &machine, &live, Asked::Default, now_ms).await?;
    let status = if fields.is_empty() { 200 } else { 400 };
    let history =
        inertia::lazy(async move || CycleHistory::load(&shop, machine.id, before, now_ms).await);
    let MachineReadingsPage {
        machine,
        window,
        limits,
        links,
        series,
        totals,
        latest,
        server_now_ms,
        threshold_ms,
        cycles_in_window,
    } = page;
    let props = props! {
        machine, window, limits, links, series, totals, latest, server_now_ms, threshold_ms,
        cycles_in_window, history => history, fields,
    };
    Ok(inertia::render("MachineReadings", props).with_status(status))
}
