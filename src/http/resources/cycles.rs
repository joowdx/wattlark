//! Cycles as the screens show them (spec 002 contracts/ui-props.md): each with its flags, the
//! gaps it was linked to and the profile version that detected it, plus a machine's history by
//! shop-local day.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use laravel::str::Uuid;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::{
    ApplianceProfile, Cycle, CycleGap, CycleStatus, Event, EventFilter, EventKind, GapCause,
    IncompleteReason, Shop, UnrecognisedActivity,
};
use crate::support::shop_time;

/// How many shop-local days one history page covers.
pub const HISTORY_DAYS: i64 = 7;

#[derive(Debug, Clone, Serialize)]
pub struct CycleGapView {
    pub event_id: Uuid,
    pub cause: Option<GapCause>,
    pub started_ms: i64,
    pub ended_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProfileRef {
    pub key: String,
    pub version: i64,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CycleView {
    pub id: Uuid,
    pub started_ms: i64,
    pub ended_ms: Option<i64>,
    pub status: CycleStatus,
    pub incomplete_reason: Option<IncompleteReason>,
    pub spans_gap: bool,
    pub boundary_uncertain: bool,
    pub profile_not_validated: bool,
    pub energy_wh: Option<f64>,
    pub peak_w: Option<f64>,
    pub gaps: Vec<CycleGapView>,
    pub profile: ProfileRef,
}

impl CycleView {
    pub async fn one(c: Cycle) -> laravel::Result<Self> {
        let mut views = Self::list(vec![c]).await?;
        Ok(views.remove(0))
    }

    pub async fn list(cycles: Vec<Cycle>) -> laravel::Result<Vec<Self>> {
        let mut profiles: HashMap<Uuid, ProfileRef> = HashMap::new();
        let mut views = Vec::with_capacity(cycles.len());
        for c in cycles {
            if let Entry::Vacant(slot) = profiles.entry(c.profile_id) {
                let p = ApplianceProfile::find_by_id(c.profile_id).await?;
                let p = p.ok_or_else(|| laravel::Error::msg("cycle without its profile"))?;
                slot.insert(ProfileRef {
                    key: p.key,
                    version: p.version,
                    name: p.name,
                });
            }
            let mut gaps = Vec::new();
            for id in CycleGap::events_of(c.id).await? {
                if let Some(e) = Event::find(id).await? {
                    gaps.push(CycleGapView {
                        event_id: e.id,
                        cause: e.cause,
                        started_ms: e.started_ms,
                        ended_ms: e.ended_ms,
                    });
                }
            }
            views.push(Self {
                id: c.id,
                started_ms: c.started_ms,
                ended_ms: c.ended_ms,
                status: c.status,
                incomplete_reason: c.incomplete_reason,
                spans_gap: c.spans_gap,
                boundary_uncertain: c.boundary_uncertain,
                profile_not_validated: c.profile_not_validated,
                energy_wh: c.energy_wh,
                peak_w: c.peak_w,
                gaps,
                profile: profiles[&c.profile_id].clone(),
            });
        }
        Ok(views)
    }
}

/// The shop-local date of an instant.
fn local_date(ms: i64, zone: &str) -> laravel::Result<Date> {
    Ok(laravel::time::Timestamp::from_millisecond(ms)?
        .in_tz(zone)?
        .date())
}

/// Cycles the machine started since local midnight in the shop's zone.
pub async fn cycles_today(shop: &Shop, machine: Uuid, now_ms: i64) -> laravel::Result<i64> {
    let from = shop_time::day_start_ms(now_ms, &shop.time_zone)?;
    Cycle::started_between_count(machine, from, i64::MAX).await
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum HistoryItem {
    Cycle {
        cycle: CycleView,
    },
    Gap {
        event_id: Uuid,
        cause: Option<GapCause>,
        started_ms: i64,
        ended_ms: Option<i64>,
    },
    Unrecognised {
        started_ms: i64,
        ended_ms: i64,
        energy_wh: f64,
        peak_w: f64,
    },
}

impl HistoryItem {
    fn started_ms(&self) -> i64 {
        match self {
            Self::Cycle { cycle } => cycle.started_ms,
            Self::Gap { started_ms, .. } | Self::Unrecognised { started_ms, .. } => *started_ms,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct HistoryDay {
    pub date: String,
    pub count: usize,
    pub items: Vec<HistoryItem>,
}

#[derive(Debug, Serialize)]
pub struct CycleHistory {
    pub days: Vec<HistoryDay>,
    /// Pass as `?before=` for the older days; none when nothing is older.
    pub before: Option<String>,
}

/// The [`HISTORY_DAYS`] shop-local days of one history page.
pub struct HistoryDays {
    first_day: Date,
    pub from_ms: i64,
    pub to_ms: i64,
}

impl HistoryDays {
    /// Those before `before`; with none, through today.
    pub fn before(before: Option<Date>, shop: &Shop, now_ms: i64) -> laravel::Result<Self> {
        let zone = shop.time_zone.as_str();
        let end_day = match before {
            Some(d) => d,
            None => local_date(now_ms, zone)?.tomorrow()?,
        };
        let first_day = end_day.checked_sub(laravel::time::Span::new().days(HISTORY_DAYS))?;
        Ok(Self {
            first_day,
            from_ms: shop_time::local_midnight_ms(first_day, zone)?,
            to_ms: shop_time::local_midnight_ms(end_day, zone)?,
        })
    }

    pub fn contains(&self, ms: i64) -> bool {
        (self.from_ms..self.to_ms).contains(&ms)
    }
}

impl CycleHistory {
    /// The days before `before`, newest first, each with its cycles, gaps and unrecognised activity, newest first.
    pub async fn load(
        shop: &Shop,
        machine: Uuid,
        before: Option<Date>,
        now_ms: i64,
    ) -> laravel::Result<Self> {
        let zone = shop.time_zone.as_str();
        let HistoryDays {
            first_day,
            from_ms: from,
            to_ms: to,
        } = HistoryDays::before(before, shop, now_ms)?;
        let mut items: Vec<HistoryItem> = Vec::new();
        let cycles = Cycle::of_machine_between(machine, from, to).await?;
        items.extend(
            CycleView::list(cycles)
                .await?
                .into_iter()
                .map(|cycle| HistoryItem::Cycle { cycle }),
        );
        for e in machine_gaps(shop.id, machine, from, to).await? {
            items.push(HistoryItem::Gap {
                event_id: e.id,
                cause: e.cause,
                started_ms: e.started_ms,
                ended_ms: e.ended_ms,
            });
        }
        for u in UnrecognisedActivity::of_machine_between(machine, from, to).await? {
            items.push(HistoryItem::Unrecognised {
                started_ms: u.started_ms,
                ended_ms: u.ended_ms,
                energy_wh: u.energy_wh,
                peak_w: u.peak_w,
            });
        }
        items.sort_by_key(|i| std::cmp::Reverse(i.started_ms()));
        let mut days: Vec<HistoryDay> = Vec::new();
        for item in items {
            let date = local_date(item.started_ms(), zone)?.to_string();
            if days.last().is_none_or(|d| d.date != date) {
                days.push(HistoryDay {
                    date,
                    count: 0,
                    items: Vec::new(),
                });
            }
            let day = days.last_mut().expect("pushed above");
            day.count += matches!(item, HistoryItem::Cycle { .. }) as usize;
            day.items.push(item);
        }
        let older = has_older(shop.id, machine, from).await?;
        Ok(Self {
            days,
            before: older.then(|| first_day.to_string()),
        })
    }
}

/// The gaps that began between the two times.
async fn machine_gaps(
    shop: Uuid,
    machine: Uuid,
    from: i64,
    to: i64,
) -> laravel::Result<Vec<Event>> {
    let mut gaps = Event::page(EventFilter {
        shop,
        machine: Some(machine),
        kind: Some(EventKind::Gap),
        from_ms: Some(from),
        to_ms: Some(to),
        limit: i64::MAX,
        ..EventFilter::default()
    })
    .await?;
    gaps.retain(|gap| gap.started_ms >= from);
    Ok(gaps)
}

async fn has_older(shop: Uuid, machine: Uuid, before_ms: i64) -> laravel::Result<bool> {
    Ok(
        Cycle::started_between_count(machine, i64::MIN, before_ms).await? > 0
            || !UnrecognisedActivity::of_machine_between(machine, i64::MIN, before_ms)
                .await?
                .is_empty()
            || !machine_gaps(shop, machine, i64::MIN, before_ms)
                .await?
                .is_empty(),
    )
}
