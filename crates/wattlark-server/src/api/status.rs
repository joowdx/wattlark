//! Shop status and the live feed (contracts/http-api.md "Status, live feed and events").

use std::collections::HashMap;
use std::convert::Infallible;

use axum::Json;
use axum::extract::State;
use axum::response::sse::{Event, KeepAlive, Sse};
use futures::stream::{self, Stream, StreamExt};
use serde_json::{Value, json};
use tokio::sync::broadcast::error::RecvError;
use wattlark_core::{DeviceId, ShopId};

use super::{ApiError, ApiPath, AppState};
use crate::auth::Owner;
use crate::state::{DeviceLive, LiveKind, LiveMsg};
use crate::store::{devices, machines};

pub async fn status(
    State(s): State<AppState>,
    _o: Owner,
    ApiPath(shop): ApiPath<i64>,
) -> Result<Json<Value>, ApiError> {
    let shop = ShopId(shop);
    super::shops::require(&s, shop).await?;
    let now = s.clock.wall_ms();
    let pool = s.store.reader();
    let devices: HashMap<i64, devices::Device> = devices::list(pool, shop)
        .await?
        .into_iter()
        .map(|d| (d.id, d))
        .collect();
    let live = s.supervisor.live().snapshot();
    let mut out = Vec::new();
    for m in machines::list(pool, shop)
        .await?
        .into_iter()
        .filter(|m| m.active)
    {
        let base = json!({
            "machine_id": m.id,
            "machine_name": m.name,
            "kind": m.kind,
            "device_id": m.device_id,
        });
        let Some(d) = m.device_id.and_then(|d| devices.get(&d)) else {
            out.push(merge(
                base,
                json!({
                    "ip": null,
                    "state": "unassigned",
                    "gap_cause": null,
                    "since_ms": unassigned_since(&s, m.id).await?,
                    "last_reading": null,
                }),
            ));
            continue;
        };
        out.push(merge(base, device_status(&s, d, &live, now).await?));
    }
    // Registered plugs on no machine, so the owner does not lose them (005 AS2-4).
    let mut loose: Vec<&devices::Device> = devices
        .values()
        .filter(|d| d.machine_id.is_none())
        .collect();
    loose.sort_by_key(|d| d.id);
    let mut unassigned = Vec::new();
    for d in loose {
        let base = json!({ "device_id": d.id, "mac": d.mac });
        unassigned.push(merge(base, device_status(&s, d, &live, now).await?));
    }
    Ok(Json(json!({
        "shop_id": shop.0,
        "generated_ms": now,
        "machines": out,
        "unassigned": unassigned,
    })))
}

/// `ip`, `state`, `gap_cause`, `since_ms` and `last_reading` of a registered device.
async fn device_status(
    s: &AppState,
    d: &devices::Device,
    live: &HashMap<DeviceId, DeviceLive>,
    now: i64,
) -> Result<Value, ApiError> {
    let pool = s.store.reader();
    let l = live.get(&DeviceId(d.id)).filter(|_| d.enabled);
    let last_reading = match l.and_then(|l| l.last_reading.as_ref()) {
        Some(r) => json!(r),
        None => last_reading(s, d.id).await?,
    };
    let ip = l.and_then(|l| l.ip.clone()).or_else(|| d.last_ip.clone());
    let (state, cause, since) = if !d.enabled {
        let since: Option<i64> = sqlx::query_scalar(
            "SELECT max(started_ms) FROM events WHERE device_id = ? AND kind = 'device_disabled'",
        )
        .bind(d.id)
        .fetch_one(pool)
        .await?;
        (json!("disabled"), None, since.unwrap_or(now))
    } else if let Some(l) = l {
        (json!(l.state), l.gap_cause.map(str::to_string), l.since_ms)
    } else {
        // No poller yet (it starts within a tick): report the open gap, if any.
        let gap: Option<(String, i64)> = sqlx::query_as(
            "SELECT cause, started_ms FROM events
             WHERE device_id = ? AND kind = 'gap' AND ended_ms IS NULL",
        )
        .bind(d.id)
        .fetch_optional(pool)
        .await?;
        match gap {
            Some((cause, started)) => (json!("gap"), Some(cause), started),
            None => (json!("recording"), None, now),
        }
    };
    Ok(json!({
        "ip": ip,
        "state": state,
        "gap_cause": cause,
        "since_ms": since,
        "last_reading": last_reading,
    }))
}

fn merge(mut a: Value, b: Value) -> Value {
    if let (Some(a), Value::Object(b)) = (a.as_object_mut(), b) {
        a.extend(b);
    }
    a
}

/// When a machine without a device lost its last one, or else when it was created.
async fn unassigned_since(s: &AppState, machine: i64) -> Result<i64, ApiError> {
    let since: Option<i64> = sqlx::query_scalar(
        "SELECT coalesce(
             (SELECT max(to_ms) FROM machine_devices WHERE machine_id = ?1),
             (SELECT min(ts_ms) FROM audit_log WHERE entity = 'machine' AND entity_id = ?1))",
    )
    .bind(machine)
    .fetch_one(s.store.reader())
    .await?;
    Ok(since.unwrap_or(0))
}

async fn last_reading(s: &AppState, device: i64) -> Result<Value, ApiError> {
    let row: Option<super::readings::Raw> = sqlx::query_as(
        "SELECT ts_ms, power_w, voltage_v, current_a, relay_on FROM readings
         WHERE device_id = ? ORDER BY ts_ms DESC LIMIT 1",
    )
    .bind(device)
    .fetch_optional(s.store.reader())
    .await?;
    Ok(json!(row))
}

/// `text/event-stream`: the current state and latest reading of every device in the shop, then
/// each change as it happens.
pub async fn live(
    State(s): State<AppState>,
    _o: Owner,
    ApiPath(shop): ApiPath<i64>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, ApiError> {
    let shop = ShopId(shop);
    super::shops::require(&s, shop).await?;
    let live = s.supervisor.live();
    let rx = live.subscribe();
    let mut current: Vec<(DeviceId, DeviceLive)> = live
        .snapshot()
        .into_iter()
        .filter(|(_, l)| l.shop == shop)
        .collect();
    current.sort_by_key(|(id, _)| id.0);
    let mut first = Vec::new();
    for (device, l) in current {
        first.push(Ok(event(LiveKind::State, device, &l)));
        if l.last_reading.is_some() {
            first.push(Ok(event(LiveKind::Reading, device, &l)));
        }
    }
    let changes = stream::unfold(rx, move |mut rx| async move {
        loop {
            match rx.recv().await {
                Ok(LiveMsg { kind, device, live }) if live.shop == shop => {
                    return Some((Ok(event(kind, device, &live)), rx));
                }
                Ok(_) | Err(RecvError::Lagged(_)) => continue,
                Err(RecvError::Closed) => return None,
            }
        }
    });
    Ok(Sse::new(stream::iter(first).chain(changes)).keep_alive(KeepAlive::default()))
}

fn event(kind: LiveKind, device: DeviceId, l: &DeviceLive) -> Event {
    let machine = l.machine.map(|m| m.0);
    let (name, data) = match kind {
        LiveKind::State => (
            "state",
            json!({
                "device_id": device.0,
                "machine_id": machine,
                "state": l.state,
                "gap_cause": l.gap_cause,
                "since_ms": l.since_ms,
            }),
        ),
        LiveKind::Reading => {
            let mut data = json!(l.last_reading);
            if let Some(o) = data.as_object_mut() {
                o.insert("device_id".into(), json!(device.0));
                o.insert("machine_id".into(), json!(machine));
            }
            ("reading", data)
        }
    };
    Event::default().event(name).data(data.to_string())
}
