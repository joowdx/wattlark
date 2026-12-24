//! One machine's sales, cycles and blind stretches on one timeline (004 US4).

use laravel::config::Section;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::json;

use crate::actions::reconciliations::timeline::timeline;
use crate::actions::reconciliations::{Period, reconcile};
use crate::config::Wattlark;
use crate::http::requests::days::Refused;
use crate::http::requests::reconciliations::MachinePeriodQuery;
use crate::http::resources::{
    PeriodResource, RowResource, StretchResource, TimelineEntryResource, TogetherResource,
};
use crate::models::{Machine, ReconciliationInputs, Shift, Shop, User};
use crate::services::Clock;

pub async fn show(
    machine: Machine,
    clock: Inject<dyn Clock>,
    config: Section<Wattlark>,
    Query(query): Query<MachinePeriodQuery>,
) -> laravel::Result<Page> {
    let (now, grace) = (
        clock.wall_ms(),
        config.reconciliation_grace.as_millis() as i64,
    );
    let shop = Shop::find(machine.shop_id).await?.or_abort(404)?;
    let (period, resource, fields) = match &query.shift {
        Some(_) if query.from.is_some() || query.to.is_some() => {
            let refused = Refused::from([(
                "shift".to_owned(),
                "Choose a shift or a range of days, not both.".to_owned(),
            )]);
            (None, days(&query), refused)
        }
        Some(id) => {
            let shift = shift_of(&machine, id).await?;
            let opener = User::names([shift.opened_by]).await?;
            let resource = PeriodResource::Shift {
                shift_id: shift.id,
                attendant: opener.get(&shift.opened_by).cloned().unwrap_or_default(),
                opened_ms: shift.opened_ms,
                closed_ms: shift.closed_ms,
            };
            (Some(Period::Shift(shift.id)), resource, Refused::new())
        }
        None => {
            let filter = query.days().or_today(now, &shop.time_zone)?;
            let resource = PeriodResource::Days {
                from: filter.from.clone(),
                to: filter.to.clone(),
                attendant: None,
            };
            match filter.period(&shop, &[]).await? {
                Ok(period) => (Some(period), resource, Refused::new()),
                Err(refused) => (None, resource, refused),
            }
        }
    };

    let (mut row, mut no_shift, mut entries, mut shop_stretches, mut open) =
        (None, None, Vec::new(), Vec::new(), false);
    let mut together = Vec::new();
    if let Some(period) = period {
        let inputs = ReconciliationInputs::load(shop.id, &period, grace, now).await?;
        let whole = reconcile(&inputs, &period, grace, now);
        let line = timeline(&inputs, &period, machine.id, grace, now).or_abort(404)?;
        let recorders: Vec<Uuid> = inputs.lines.iter().map(|l| l.recorded_by).collect();
        let names = User::names(recorders).await?;
        row = Some(RowResource::new(&line.row, &resource));
        no_shift = line
            .no_shift
            .map(|row| RowResource::no_shift(&row, &resource));
        entries = line
            .entries
            .iter()
            .map(|e| TimelineEntryResource::new(e, &names))
            .collect();
        shop_stretches = whole
            .shop_stretches
            .iter()
            .map(StretchResource::from)
            .collect();
        open = whole.open;
        together = TogetherResource::many(&whole, &inputs).await?;
    }
    let status = if fields.is_empty() { 200 } else { 400 };
    Ok(inertia::render(
        "Reconciliation/Machine",
        props! {
            period => resource,
            machine => json!({
                "id": machine.id,
                "name": machine.name,
                "kind": machine.kind,
                "active": machine.active,
            }),
            row,
            no_shift,
            shop_stretches,
            entries,
            open,
            together,
            shop_id => shop.id,
            grace_minutes => grace / 60_000,
            filters => query,
            fields,
        },
    )
    .with_status(status))
}

fn days(query: &MachinePeriodQuery) -> PeriodResource {
    PeriodResource::Days {
        from: query.from.clone(),
        to: query.to.clone(),
        attendant: None,
    }
}

/// The shift named in the address, when it is one of the machine's shop.
async fn shift_of(machine: &Machine, id: &str) -> laravel::Result<Shift> {
    let id: Uuid = id.trim().parse().ok().or_abort(404)?;
    let shift = Shift::find(id).await?.or_abort(404)?;
    if shift.shop_id != machine.shop_id {
        laravel::abort!(404);
    }
    Ok(shift)
}
