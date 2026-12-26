//! A machine's readings (`GET /shops/{shop}/machines/{machine}/readings`): a window of them as a
//! chart and a list (005, 008), and the machine's cycle history.

use std::collections::BTreeMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{Validate, ValidationError};

use crate::http::resources::{Asked, CycleHistory, MachineReadingsPage, MachineStay};
use crate::http::resources::{LATE_MS, MAX_MS, MIN_MS};
use crate::models::{Machine, Shop};
use crate::rules::{Alone, LocalDate, LocalDateTime, LocalSpan, NotAfterNow, Paired, WholeBetween};
use crate::services::recorder::Recorder;
use crate::services::{Clock, Drivers};
use crate::support::shop_time;

/// The window (`?from&to` or `?last=`, 008 R1) and `?before=YYYY-MM-DD`, which pages the history
/// to older days.
#[laravel::query]
pub struct ReadingsQuery {
    #[default]
    pub from: String,
    #[default]
    pub to: String,
    #[default]
    pub last: String,
    #[default]
    pub before: String,
}

/// Every check on the address; `zone` and `now_ms` are what the window rules read (R2).
#[derive(Validate)]
struct Asking {
    #[validate(
        LocalDateTime.message("Enter a date and time."),
        Paired("to").message("Enter both a start and an end.")
    )]
    from: String,
    #[validate(
        LocalDateTime.message("Enter a date and time."),
        LocalSpan::after("from").message("End after the start."),
        LocalSpan::within("from", 1, MAX_MS).message("Choose 12 hours or less."),
        LocalSpan::within("from", MIN_MS, MAX_MS).message("Choose at least 1 minute."),
        NotAfterNow::in_field("now_ms", LATE_MS).message("End at now or earlier.")
    )]
    to: String,
    #[validate(
        Alone("from").message("Choose from and to, or a length, not both."),
        WholeBetween(MIN_MS / 1000, MAX_MS / 1000).message("Choose 1 minute to 12 hours.")
    )]
    last: String,
    #[validate(LocalDate.message("Enter a date as YYYY-MM-DD."))]
    before: Option<String>,
    zone: String,
    now_ms: i64,
}

impl Asking {
    /// The window asked for; only called once every check has passed.
    fn window(&self) -> Asked {
        let local = |t: &str| shop_time::local_ms(t.trim(), &self.zone);
        match (local(&self.from), local(&self.to), self.last.trim().parse()) {
            (Some(from), Some(to), _) => Asked::Between(from, to),
            (_, _, Ok(seconds)) => Asked::Last(seconds),
            _ => Asked::Default,
        }
    }
}

pub async fn index(
    shop: Shop,
    machine: Machine,
    clock: Inject<dyn Clock>,
    drivers: Inject<Drivers>,
    recorder: Inject<Recorder>,
    Query(query): Query<ReadingsQuery>,
) -> laravel::Result<Page> {
    if machine.shop_id != shop.id {
        laravel::abort!(404);
    }
    let now_ms = clock.wall_ms();
    let typed = query.before.trim();
    let asked = Asking {
        from: query.from,
        to: query.to,
        last: query.last,
        before: (!typed.is_empty()).then(|| typed.to_owned()),
        zone: shop.time_zone.clone(),
        now_ms,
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
    let window = match fields.is_empty() {
        true => asked.window(),
        false => Asked::Default,
    };
    let live = recorder.live().snapshot();
    let page = MachineReadingsPage::load(&shop, &machine, &live, &drivers, window, now_ms).await?;
    let status = if fields.is_empty() { 200 } else { 400 };
    let id = machine.id;
    let of_shop = shop.clone();
    let orders = inertia::lazy(async move || MachineStay::list(&of_shop, id, before, now_ms).await);
    let history = inertia::lazy(async move || CycleHistory::load(&shop, id, before, now_ms).await);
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
        cycles_in_window, history => history, orders => orders, fields,
    };
    Ok(inertia::render("MachineReadings", props).with_status(status))
}
