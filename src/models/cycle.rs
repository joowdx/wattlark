use laravel::db;
use laravel::model::model;
use laravel::prelude::*;
use laravel::str::{self, Uuid};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CycleStatus {
    InProgress,
    Complete,
    Incomplete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum IncompleteReason {
    StartInGap,
    EndInGap,
    StoppedMidway,
    MeterChanged,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CycleFlag {
    SpansGap,
    BoundaryUncertain,
}

/// A detected cycle. Inserted in progress, closed exactly once; the store refuses deletes and
/// any other change (data-model.md).
#[model]
pub struct Cycle {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub machine_id: Uuid,
    pub channel_id: Uuid,
    pub profile_id: Uuid,
    pub started_ms: i64,
    pub ended_ms: Option<i64>,
    pub status: CycleStatus,
    pub incomplete_reason: Option<IncompleteReason>,
    pub spans_gap: bool,
    pub boundary_uncertain: bool,
    pub profile_not_validated: bool,
    pub energy_wh: Option<f64>,
    pub peak_w: Option<f64>,
    pub created_ms: i64,
}

/// Who metered a cycle and with which profile version.
#[derive(Clone, Copy, Debug)]
pub struct Witness {
    pub shop_id: Uuid,
    pub machine_id: Uuid,
    pub channel_id: Uuid,
    pub profile_id: Uuid,
    pub profile_validated: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Closing {
    pub ended_ms: i64,
    pub reason: Option<IncompleteReason>,
    pub energy_wh: f64,
    pub peak_w: f64,
}

impl Cycle {
    /// Inserts an in-progress cycle; replaying the same start is a no-op (FR-011).
    pub async fn open(w: Witness, started_ms: i64) -> laravel::Result<()> {
        let id = str::uuid7();
        let not_validated = i64::from(!w.profile_validated);
        let now = crate::support::now_ms();
        let (shop, machine, channel, profile) =
            (w.shop_id, w.machine_id, w.channel_id, w.profile_id);
        db::query!(
            "INSERT INTO cycles (id, shop_id, machine_id, channel_id, profile_id, started_ms,
                                 status, profile_not_validated, created_ms)
             VALUES ({id}, {shop}, {machine}, {channel}, {profile}, {started_ms}, 'in_progress',
                     {not_validated}, {now})
             ON CONFLICT (machine_id, started_ms) DO NOTHING"
        )
        .insert()
        .await?;
        Ok(())
    }

    pub async fn flag(machine_id: Uuid, started_ms: i64, flag: CycleFlag) -> laravel::Result<()> {
        let sql = match flag {
            CycleFlag::SpansGap => db::query!(
                "UPDATE cycles SET spans_gap = 1
                 WHERE machine_id = {machine_id} AND started_ms = {started_ms} AND ended_ms IS NULL"
            ),
            CycleFlag::BoundaryUncertain => db::query!(
                "UPDATE cycles SET boundary_uncertain = 1
                 WHERE machine_id = {machine_id} AND started_ms = {started_ms} AND ended_ms IS NULL"
            ),
        };
        sql.update().await?;
        Ok(())
    }

    /// Closes the cycle if it is still open; a closed one is left as it is.
    pub async fn close(machine_id: Uuid, started_ms: i64, c: Closing) -> laravel::Result<()> {
        let status = if c.reason.is_some() {
            "incomplete"
        } else {
            "complete"
        };
        let reason = c.reason.map(reason_name);
        let (ended, energy, peak) = (c.ended_ms, c.energy_wh, c.peak_w);
        db::query!(
            "UPDATE cycles SET ended_ms = {ended}, status = {status}, incomplete_reason = {reason},
                               energy_wh = {energy}, peak_w = {peak}
             WHERE machine_id = {machine_id} AND started_ms = {started_ms} AND ended_ms IS NULL"
        )
        .update()
        .await?;
        Ok(())
    }

    pub async fn open_of_machine(machine_id: Uuid) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::machine_id.eq(machine_id))
            .filter(Self::ended_ms.is_null())
            .first()
            .await
    }

    /// The latest closed cycle; a machine's cycles never overlap, so it also ended last.
    pub async fn last_ended_of_machine(machine_id: Uuid) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::machine_id.eq(machine_id))
            .filter(Self::ended_ms.is_not_null())
            .order_by(Self::started_ms.desc())
            .first()
            .await
    }

    /// The shop's open cycles, one a machine at most.
    pub async fn open_in(shop: Uuid) -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::shop_id.eq(shop))
            .filter(Self::ended_ms.is_null())
            .get()
            .await
    }

    /// [`Self::last_ended_of_machine`] for every machine of the shop at once.
    pub async fn last_ended_in(shop: Uuid) -> laravel::Result<Vec<Self>> {
        db::query!(
            "SELECT c.* FROM machines m
             JOIN cycles c ON c.id = (SELECT e.id FROM cycles e
                                      WHERE e.machine_id = m.id AND e.ended_ms IS NOT NULL
                                      ORDER BY e.started_ms DESC LIMIT 1)
             WHERE m.shop_id = {shop}"
        )
        .select_as()
        .await
    }

    pub async fn find_started(machine_id: Uuid, started_ms: i64) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::machine_id.eq(machine_id))
            .filter(Self::started_ms.eq(started_ms))
            .first()
            .await
    }

    /// Cycles of a machine that started in `[from_ms, to_ms)`, oldest first.
    pub async fn of_machine_between(
        machine_id: Uuid,
        from_ms: i64,
        to_ms: i64,
    ) -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::machine_id.eq(machine_id))
            .filter(Self::started_ms.ge(from_ms))
            .filter(Self::started_ms.lt(to_ms))
            .order_by(Self::started_ms)
            .get()
            .await
    }

    /// The machine's cycles that overlap `[from_ms, to_ms)`, open ones included, oldest first.
    pub async fn overlapping(
        machine_id: Uuid,
        from_ms: i64,
        to_ms: i64,
    ) -> laravel::Result<Vec<Self>> {
        db::query!(
            "SELECT * FROM cycles WHERE machine_id = {machine_id}
               AND started_ms < {to_ms} AND (ended_ms IS NULL OR ended_ms >= {from_ms})
             ORDER BY started_ms"
        )
        .select_as()
        .await
    }

    /// The shop's cycles that had not ended by `ms`, open ones included.
    pub async fn not_ended_by(shop: Uuid, ms: i64) -> laravel::Result<Vec<Self>> {
        db::query!(
            "SELECT * FROM cycles
             WHERE shop_id = {shop} AND (ended_ms IS NULL OR ended_ms > {ms})"
        )
        .select_as()
        .await
    }

    pub async fn started_between_count(
        machine_id: Uuid,
        from_ms: i64,
        to_ms: i64,
    ) -> laravel::Result<i64> {
        db::query!(
            "SELECT count(*) FROM cycles
             WHERE machine_id = {machine_id} AND started_ms >= {from_ms} AND started_ms < {to_ms}"
        )
        .select_one_as::<i64>()
        .await
        .map(Option::unwrap_or_default)
    }

    /// The last activity end the machine has on record, cycles and unrecognised activity alike.
    pub async fn latest_end(machine_id: Uuid) -> laravel::Result<Option<i64>> {
        db::query!(
            "SELECT max(e) FROM (
                SELECT max(ended_ms) AS e FROM cycles WHERE machine_id = {machine_id}
                UNION ALL
                SELECT max(ended_ms) AS e FROM unrecognised_activity WHERE machine_id = {machine_id}
             )"
        )
        .select_one_as::<Option<i64>>()
        .await
        .map(Option::flatten)
    }
}

/// Links a cycle to a stored gap or relay-off event that overlaps one of its gaps.
pub struct CycleGap;

impl CycleGap {
    pub async fn link(cycle_id: Uuid, event_id: Uuid) -> laravel::Result<()> {
        db::query!(
            "INSERT INTO cycle_gaps (cycle_id, event_id) VALUES ({cycle_id}, {event_id})
             ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
        Ok(())
    }

    pub async fn events_of(cycle_id: Uuid) -> laravel::Result<Vec<Uuid>> {
        db::query!("SELECT event_id FROM cycle_gaps WHERE cycle_id = {cycle_id} ORDER BY event_id")
            .select_as::<Uuid>()
            .await
    }
}

fn reason_name(r: IncompleteReason) -> &'static str {
    match r {
        IncompleteReason::StartInGap => "start_in_gap",
        IncompleteReason::EndInGap => "end_in_gap",
        IncompleteReason::StoppedMidway => "stopped_midway",
        IncompleteReason::MeterChanged => "meter_changed",
    }
}
