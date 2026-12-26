use laravel::db;
use laravel::model::model;
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    Gap,
    RelayOff,
    MeterRestarted,
    AddressChanged,
    WrongMeter,
    MeterDisabled,
    MeterEnabled,
    ClockAdjusted,
    StorageLow,
}

/// Why a gap happened, in the words the owner reads (spec 001).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum GapCause {
    ServerStopped,
    ServerOffline,
    RouterUnreachable,
    MeterUnreachable,
    MeterError,
    AuthFailed,
    MeterRestarted,
}

impl GapCause {
    /// The server lost its own network, so no meter could be read (009 R5).
    pub fn is_server_side(self) -> bool {
        matches!(self, Self::ServerOffline | Self::RouterUnreachable)
    }

    /// No meter of the shop could be read, so reconciliation lists it once for the shop (004 R5).
    pub fn is_shop_wide(self) -> bool {
        matches!(
            self,
            Self::ServerStopped | Self::ServerOffline | Self::RouterUnreachable
        )
    }
}

/// A witness event. The store refuses deletes and every update except closing an open event
/// (`ended_ms`, `cause`, `detail`).
#[model]
pub struct Event {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub meter_id: Option<Uuid>,
    /// The channel that a `relay_off` or a `gap` is of; none when it is the whole meter's.
    pub channel_id: Option<Uuid>,
    /// The machine when the event is of exactly one.
    pub machine_id: Option<Uuid>,
    pub kind: EventKind,
    pub cause: Option<GapCause>,
    pub started_ms: i64,
    pub ended_ms: Option<i64>,
    #[default]
    pub detail: String,
    pub actor_user_id: Option<Uuid>,
}

/// What a closing event adds; `None` keeps the stored value.
#[derive(Debug, Clone, Default)]
pub struct Closing {
    pub cause: Option<GapCause>,
    pub detail: Option<String>,
}

impl Event {
    /// Closes the event at `ended_ms` if it is still open.
    pub async fn close(id: Uuid, ended_ms: i64, with: Closing) -> laravel::Result<()> {
        let cause = with.cause.map(name);
        let detail = with.detail;
        db::query!(
            "UPDATE events SET ended_ms = {ended_ms}, cause = coalesce({cause}, cause),
                    detail = coalesce({detail}, detail)
             WHERE id = {id} AND ended_ms IS NULL"
        )
        .update()
        .await?;
        Ok(())
    }

    /// Closes every open event at `at` (never before its start), noting why. Returns the meters
    /// that were in a gap. Used at startup for what a stopped server left open.
    pub async fn close_all_open(at: i64, note: &str) -> laravel::Result<Vec<Uuid>> {
        let open_gaps = Self::query()
            .filter(Self::ended_ms.is_null())
            .filter(Self::kind.eq(EventKind::Gap))
            .get()
            .await?;
        db::query!(
            "UPDATE events SET ended_ms = max(started_ms, {at}),
                    detail = CASE detail WHEN '' THEN {note} ELSE detail || '; ' || {note} END
             WHERE ended_ms IS NULL"
        )
        .update()
        .await?;
        let mut meters: Vec<Uuid> = open_gaps.into_iter().filter_map(|e| e.meter_id).collect();
        meters.sort_unstable();
        meters.dedup();
        Ok(meters)
    }

    /// Closes the meter's open events at `at`, noting why; returns how many were open.
    pub async fn close_open_for_meter(meter: Uuid, at: i64, note: &str) -> laravel::Result<u64> {
        db::query!(
            "UPDATE events SET ended_ms = max(started_ms, {at}),
                    detail = CASE detail WHEN '' THEN {note} ELSE detail || '; ' || {note} END
             WHERE meter_id = {meter} AND ended_ms IS NULL"
        )
        .update()
        .await
    }
}

/// Shop-wide notices (no meter), such as `storage_low`: at most one open per shop and kind.
impl Event {
    /// Shops with no open event of `kind`.
    pub async fn shops_without_open(kind: EventKind) -> laravel::Result<Vec<Uuid>> {
        let kind = name(kind);
        let rows: Vec<(Uuid,)> = db::query!(
            "SELECT id FROM shops s WHERE NOT EXISTS (
                 SELECT 1 FROM events e
                 WHERE e.shop_id = s.id AND e.kind = {kind} AND e.ended_ms IS NULL)"
        )
        .select_as()
        .await?;
        Ok(rows.into_iter().map(|(id,)| id).collect())
    }

    /// Closes every open event of `kind` at `at`; returns how many were open.
    pub async fn close_open_of_kind(kind: EventKind, at: i64) -> laravel::Result<u64> {
        let kind = name(kind);
        db::query!(
            "UPDATE events SET ended_ms = max(started_ms, {at})
             WHERE kind = {kind} AND ended_ms IS NULL"
        )
        .update()
        .await
    }
}

/// `GET /events` filters (001 http-api.md); `None` matches everything.
#[derive(Debug, Clone, Default)]
pub struct EventFilter {
    pub shop: Uuid,
    pub machine: Option<Uuid>,
    pub meter: Option<Uuid>,
    pub kind: Option<EventKind>,
    pub cause: Option<GapCause>,
    pub from_ms: Option<i64>,
    pub to_ms: Option<i64>,
    pub before_id: Option<Uuid>,
    pub limit: i64,
}

/// Reads for the status page and the event list.
impl Event {
    /// The shop's events that overlap `[from_ms, to_ms)`, newest first, paged by `before_id`.
    pub async fn page(f: EventFilter) -> laravel::Result<Vec<Self>> {
        let EventFilter {
            shop,
            machine,
            meter,
            from_ms,
            to_ms,
            before_id,
            limit,
            ..
        } = f;
        let kind = f.kind.map(name);
        let cause = f.cause.map(name);
        db::query!(
            "SELECT * FROM events WHERE shop_id = {shop}
               AND ({machine} IS NULL OR machine_id = {machine} OR (machine_id IS NULL AND EXISTS
                    (SELECT 1 FROM machine_channels f JOIN meter_channels c ON c.id = f.channel_id
                     WHERE f.machine_id = {machine} AND c.meter_id = events.meter_id
                       AND (events.channel_id IS NULL OR events.channel_id = c.id)
                       AND f.from_ms <= events.started_ms
                       AND (f.to_ms IS NULL OR f.to_ms > events.started_ms))))
               AND ({meter} IS NULL OR meter_id = {meter})
               AND ({kind} IS NULL OR kind = {kind})
               AND ({cause} IS NULL OR cause = {cause})
               AND ({from_ms} IS NULL OR ended_ms IS NULL OR ended_ms >= {from_ms})
               AND ({to_ms} IS NULL OR started_ms < {to_ms})
               AND ({before_id} IS NULL OR (started_ms, id) <
                    (SELECT started_ms, id FROM events WHERE id = {before_id}))
             ORDER BY started_ms DESC, id DESC LIMIT {limit}"
        )
        .select_as()
        .await
    }

    /// The channel's gap and relay-off events that overlap `(from_ms, to_ms)`: its own and those of
    /// its whole meter.
    pub async fn losses_overlapping(
        channel: Uuid,
        from_ms: i64,
        to_ms: i64,
    ) -> laravel::Result<Vec<Uuid>> {
        db::query!(
            "SELECT id FROM events
             WHERE meter_id = (SELECT meter_id FROM meter_channels WHERE id = {channel})
               AND (channel_id IS NULL OR channel_id = {channel})
               AND kind IN ('gap', 'relay_off')
               AND started_ms < {to_ms} AND (ended_ms IS NULL OR ended_ms > {from_ms})
             ORDER BY started_ms"
        )
        .select_as::<Uuid>()
        .await
    }

    /// The shop's open gaps, of whole meters and of single channels.
    pub async fn open_gaps_in(shop: Uuid) -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::shop_id.eq(shop))
            .filter(Self::kind.eq(EventKind::Gap))
            .filter(Self::ended_ms.is_null())
            .get()
            .await
    }

    /// Each time a meter of the shop was disabled, oldest first.
    pub async fn disabled_in(shop: Uuid) -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::shop_id.eq(shop))
            .filter(Self::kind.eq(EventKind::MeterDisabled))
            .order_by(Self::started_ms)
            .get()
            .await
    }
}

/// The stored (serde) name of an enum value.
fn name(v: impl Serialize) -> String {
    serde_json::to_value(v)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}
