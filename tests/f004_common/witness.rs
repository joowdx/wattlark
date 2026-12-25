//! What the meters witnessed: cycles, unrecognised activity, gaps, relay-off, disabling and
//! assignment changes, stored directly with the times a test names.

use app::models::{
    Cycle, CycleStatus, Event, EventKind, Fitting, GapCause, IncompleteReason, Machine, Meter,
    UnrecognisedActivity,
};
use app::support::fake::channel_of;
use laravel::db;
use laravel::model::create;

use super::{Kit, assign};

/// How a test cycle differs from a plain complete one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Incomplete,
    SpansGap,
    Boundary,
    NotValidated,
    /// Still running: no end, in progress.
    Running,
}

impl Kit {
    /// A complete cycle of `m` from `start` to `end`.
    pub async fn cycle(&self, m: &Machine, start: &str, end: &str) -> Cycle {
        self.cycle_marked(m, start, end, &[]).await
    }

    pub async fn cycle_marked(&self, m: &Machine, start: &str, end: &str, marks: &[Mark]) -> Cycle {
        let channel = self.channel_on(m, self.at(start)).await;
        let running = marks.contains(&Mark::Running);
        let incomplete = marks.contains(&Mark::Incomplete);
        create!(Cycle {
            shop_id: m.shop_id,
            machine_id: m.id,
            channel_id: channel,
            profile_id: m.profile_id,
            started_ms: self.at(start),
            ended_ms: (!running).then(|| self.at(end)),
            status: match (running, incomplete) {
                (true, _) => CycleStatus::InProgress,
                (false, true) => CycleStatus::Incomplete,
                (false, false) => CycleStatus::Complete,
            },
            incomplete_reason: incomplete.then_some(IncompleteReason::StoppedMidway),
            spans_gap: marks.contains(&Mark::SpansGap),
            boundary_uncertain: marks.contains(&Mark::Boundary),
            profile_not_validated: marks.contains(&Mark::NotValidated),
            energy_wh: Some(120.0),
            peak_w: Some(480.0),
            created_ms: self.at(start),
        })
        .await
        .unwrap()
    }

    /// The channel fitted to `m` at `at_ms`.
    async fn channel_on(&self, m: &Machine, at_ms: i64) -> laravel::str::Uuid {
        Fitting::query()
            .filter(Fitting::machine_id.eq(m.id))
            .filter(Fitting::from_ms.le(at_ms))
            .order_by(Fitting::from_ms.desc())
            .first()
            .await
            .unwrap()
            .map(|a| a.channel_id)
            .unwrap_or_else(|| channel_of(self.meter_of(m).id, 1))
    }

    pub async fn unrecognised(&self, m: &Machine, from: &str, to: &str) {
        let channel = self.channel_on(m, self.at(from)).await;
        create!(UnrecognisedActivity {
            shop_id: m.shop_id,
            machine_id: m.id,
            channel_id: channel,
            profile_id: m.profile_id,
            started_ms: self.at(from),
            ended_ms: self.at(to),
            energy_wh: 10.0,
            peak_w: 90.0,
            created_ms: self.at(to),
        })
        .await
        .unwrap();
    }

    /// A gap on `meter` from `from` to `to` (open when `None`).
    pub async fn gap(&self, meter: &Meter, from: &str, to: Option<&str>, cause: GapCause) {
        self.event(meter, EventKind::Gap, Some(cause), from, to)
            .await;
    }

    pub async fn relay_off(&self, meter: &Meter, from: &str, to: Option<&str>) {
        self.event(meter, EventKind::RelayOff, None, from, to).await;
    }

    pub async fn disable(&self, meter: &Meter, at: &str) {
        self.event(meter, EventKind::MeterDisabled, None, at, Some(at))
            .await;
    }

    pub async fn enable(&self, meter: &Meter, at: &str) {
        self.event(meter, EventKind::MeterEnabled, None, at, Some(at))
            .await;
    }

    async fn event(
        &self,
        meter: &Meter,
        kind: EventKind,
        cause: Option<GapCause>,
        from: &str,
        to: Option<&str>,
    ) {
        create!(Event {
            shop_id: meter.shop_id,
            meter_id: Some(meter.id),
            machine_id: None,
            kind,
            cause,
            started_ms: self.at(from),
            ended_ms: to.map(|t| self.at(t)),
            detail: "test".to_owned(),
            actor_user_id: None,
        })
        .await
        .unwrap();
    }

    /// Ends `m`'s open assignment at `at`.
    pub async fn unassign(&self, m: &Machine, at: &str) {
        let (id, at) = (m.id, self.at(at));
        db::query!(
            "UPDATE machine_channels SET to_ms = {at} WHERE machine_id = {id} AND to_ms IS NULL"
        )
        .update()
        .await
        .unwrap();
    }

    /// Moves `m` to `meter` at `at`.
    pub async fn move_to(&self, m: &Machine, meter: &Meter, at: &str) {
        self.unassign(m, at).await;
        assign(m, meter, self.at(at)).await;
    }
}
