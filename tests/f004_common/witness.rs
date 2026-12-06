//! What the plugs witnessed: cycles, unrecognised activity, gaps, relay-off, disabling and
//! assignment changes, stored directly with the times a test names.

use app::models::{
    Assignment, Cycle, CycleStatus, Event, EventKind, GapCause, IncompleteReason, Machine, Plug,
    UnrecognisedActivity,
};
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
        let plug = self.plug_on(m, self.at(start)).await;
        let running = marks.contains(&Mark::Running);
        let incomplete = marks.contains(&Mark::Incomplete);
        create!(Cycle {
            shop_id: m.shop_id,
            machine_id: m.id,
            device_id: plug,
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

    /// The plug assigned to `m` at `at_ms`.
    async fn plug_on(&self, m: &Machine, at_ms: i64) -> laravel::str::Uuid {
        Assignment::query()
            .filter(Assignment::machine_id.eq(m.id))
            .filter(Assignment::from_ms.le(at_ms))
            .order_by(Assignment::from_ms.desc())
            .first()
            .await
            .unwrap()
            .map(|a| a.device_id)
            .unwrap_or_else(|| self.plug_of(m).id)
    }

    pub async fn unrecognised(&self, m: &Machine, from: &str, to: &str) {
        let plug = self.plug_on(m, self.at(from)).await;
        create!(UnrecognisedActivity {
            shop_id: m.shop_id,
            machine_id: m.id,
            device_id: plug,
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

    /// A gap on `plug` from `from` to `to` (open when `None`).
    pub async fn gap(&self, plug: &Plug, from: &str, to: Option<&str>, cause: GapCause) {
        self.event(plug, EventKind::Gap, Some(cause), from, to)
            .await;
    }

    pub async fn relay_off(&self, plug: &Plug, from: &str, to: Option<&str>) {
        self.event(plug, EventKind::RelayOff, None, from, to).await;
    }

    pub async fn disable(&self, plug: &Plug, at: &str) {
        self.event(plug, EventKind::DeviceDisabled, None, at, Some(at))
            .await;
    }

    pub async fn enable(&self, plug: &Plug, at: &str) {
        self.event(plug, EventKind::DeviceEnabled, None, at, Some(at))
            .await;
    }

    async fn event(
        &self,
        plug: &Plug,
        kind: EventKind,
        cause: Option<GapCause>,
        from: &str,
        to: Option<&str>,
    ) {
        create!(Event {
            shop_id: plug.shop_id,
            device_id: Some(plug.id),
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
            "UPDATE machine_devices SET to_ms = {at} WHERE machine_id = {id} AND to_ms IS NULL"
        )
        .update()
        .await
        .unwrap();
    }

    /// Moves `m` to `plug` at `at`.
    pub async fn move_to(&self, m: &Machine, plug: &Plug, at: &str) {
        self.unassign(m, at).await;
        assign(m, plug, self.at(at)).await;
    }
}
