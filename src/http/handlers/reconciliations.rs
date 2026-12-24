//! A range of the shop's days: sales against what the plugs counted (004 US3).

use laravel::config::Section;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::reconciliations::{Reconciliation, reconcile};
use crate::config::Wattlark;
use crate::http::requests::days::Refused;
use crate::http::requests::reconciliations::ReconciliationFilter;
use crate::http::resources::{
    AttendantOption, PeriodResource, ReconciliationPage, SoldLoads, TogetherResource,
};
use crate::models::{ReconciliationInputs, Shop, User};
use crate::services::Clock;

pub async fn index(
    shop: Shop,
    clock: Inject<dyn Clock>,
    config: Section<Wattlark>,
    Query(filters): Query<ReconciliationFilter>,
) -> laravel::Result<Page> {
    let (now, grace) = (
        clock.wall_ms(),
        config.reconciliation_grace.as_millis() as i64,
    );
    let filters = filters.or_today(now, &shop.time_zone)?;
    let people: Vec<User> = User::query()
        .order_by(User::username)
        .get()
        .await?
        .into_iter()
        .filter(|u| u.is_owner() || u.shop_id == Some(shop.id))
        .collect();
    let (reconciliation, together, fields) = match filters.period(&shop, &people).await? {
        Ok(period) => {
            let inputs = ReconciliationInputs::load(shop.id, &period, grace, now).await?;
            let found = reconcile(&inputs, &period, grace, now);
            let together = TogetherResource::many(&found, &inputs).await?;
            (found, together, Refused::new())
        }
        Err(refused) => (Reconciliation::default(), Vec::new(), refused),
    };
    let attendants = people
        .iter()
        .map(|u| AttendantOption {
            id: u.id,
            username: u.username.clone(),
        })
        .collect();
    let page = ReconciliationPage::new(
        &reconciliation,
        PeriodResource::Days {
            from: filters.from.clone(),
            to: filters.to.clone(),
            attendant: filters.attendant.clone(),
        },
        attendants,
    );
    let status = if fields.is_empty() { 200 } else { 400 };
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
            shop_id => shop.id,
            grace_minutes => grace / 60_000,
            filters,
            fields,
        },
    )
    .with_status(status))
}
