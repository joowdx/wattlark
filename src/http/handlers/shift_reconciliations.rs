//! One shift's sales against what the meters counted (004 US1).

use laravel::config::Section;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::reconciliations::{Period, reconcile};
use crate::config::Wattlark;
use crate::http::resources::{PeriodResource, ReconciliationPage, SoldLoads, TogetherResource};
use crate::models::{ReconciliationInputs, Shift, User};
use crate::services::Clock;

pub async fn show(
    shift: Shift,
    clock: Inject<dyn Clock>,
    config: Section<Wattlark>,
) -> laravel::Result<Page> {
    let (now, grace) = (
        clock.wall_ms(),
        config.reconciliation_grace.as_millis() as i64,
    );
    let period = Period::Shift(shift.id);
    let inputs = ReconciliationInputs::load(shift.shop_id, &period, grace, now).await?;
    let attendant = User::names([shift.opened_by])
        .await?
        .remove(&shift.opened_by);
    let reconciliation = reconcile(&inputs, &period, grace, now);
    let together = TogetherResource::many(&reconciliation, &inputs).await?;
    let page = ReconciliationPage::new(
        &reconciliation,
        PeriodResource::Shift {
            shift_id: shift.id,
            attendant: attendant.unwrap_or_default(),
            opened_ms: shift.opened_ms,
            closed_ms: shift.closed_ms,
        },
        Vec::new(),
    );
    Ok(inertia::render(
        "Reconciliation/Index",
        props! {
            period => page.period,
            attendants => page.attendants,
            rows => page.rows,
            shop_stretches => page.shop_stretches,
            no_shift => page.no_shift,
            totals => page.totals,
            open => page.open,
            together,
            loads => SoldLoads::new(&reconciliation).await?,
            shop_id => shift.shop_id,
            grace_minutes => grace / 60_000,
        },
    ))
}
