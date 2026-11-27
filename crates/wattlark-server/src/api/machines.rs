//! Machines and assignments (contracts/http-api.md "Shops and machines").

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use wattlark_core::{DeviceId, MachineId, ShopId};

use super::{ApiError, ApiJson, ApiPath, AppState, audit_entry, unique};
use crate::auth::Owner;
use crate::store::machines::{self, KINDS, Machine};
use crate::store::{Tx, audit, devices};

fn check_name(n: &str) -> Result<(), ApiError> {
    if n.trim().is_empty() || n.chars().count() > 100 {
        return Err(ApiError::invalid("name", "name must be 1–100 characters"));
    }
    Ok(())
}

pub async fn list(
    State(s): State<AppState>,
    _o: Owner,
    ApiPath(shop): ApiPath<i64>,
) -> Result<Json<Vec<Machine>>, ApiError> {
    super::shops::require(&s, ShopId(shop)).await?;
    Ok(Json(machines::list(s.store.reader(), ShopId(shop)).await?))
}

#[derive(Deserialize)]
pub struct NewMachine {
    name: String,
    kind: String,
}

pub async fn create(
    State(s): State<AppState>,
    o: Owner,
    ApiPath(shop): ApiPath<i64>,
    ApiJson(b): ApiJson<NewMachine>,
) -> Result<(StatusCode, Json<Machine>), ApiError> {
    s.require_audit_ok()?;
    check_name(&b.name)?;
    if !KINDS.contains(&b.kind.as_str()) {
        return Err(ApiError::invalid("kind", "kind must be washer or dryer"));
    }
    super::shops::require(&s, ShopId(shop)).await?;
    let now = s.clock.wall_ms();
    let mut tx = s.store.begin().await?;
    let m = machines::create(&mut tx, ShopId(shop), &b.name, &b.kind)
        .await
        .map_err(|e| {
            unique(
                e,
                "machines.name",
                "name_taken",
                "a machine with this name exists in this shop",
            )
        })?;
    let data = json!({ "name": m.name, "kind": m.kind });
    audit::append(
        &mut tx,
        now,
        audit_entry(&o, Some(ShopId(shop)), "machine", m.id, "create", data),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(m)))
}

#[derive(Deserialize)]
pub struct MachinePatch {
    name: Option<String>,
    active: Option<bool>,
}

pub async fn update(
    State(s): State<AppState>,
    o: Owner,
    ApiPath(id): ApiPath<i64>,
    ApiJson(b): ApiJson<MachinePatch>,
) -> Result<Json<Machine>, ApiError> {
    s.require_audit_ok()?;
    if let Some(n) = &b.name {
        check_name(n)?;
    }
    let now = s.clock.wall_ms();
    let mut tx = s.store.begin().await?;
    let before = machines::get(&mut tx, MachineId(id))
        .await?
        .ok_or_else(ApiError::not_found)?;
    let m = machines::update(&mut tx, MachineId(id), b.name.as_deref(), b.active)
        .await
        .map_err(|e| {
            unique(
                e,
                "machines.name",
                "name_taken",
                "a machine with this name exists in this shop",
            )
        })?
        .ok_or_else(ApiError::not_found)?;
    let mut data = Map::new();
    if b.name.is_some() {
        data.insert("name".into(), json!(m.name));
    }
    if let Some(a) = b.active {
        data.insert("active".into(), json!(a));
    }
    let shop = Some(ShopId(before.shop_id));
    audit::append(
        &mut tx,
        now,
        audit_entry(&o, shop, "machine", id, "update", Value::Object(data)),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(m))
}

#[derive(Deserialize)]
pub struct DeviceRef {
    device_id: Option<i64>,
}

pub async fn set_device(
    State(s): State<AppState>,
    o: Owner,
    ApiPath(id): ApiPath<i64>,
    ApiJson(b): ApiJson<DeviceRef>,
) -> Result<Json<Machine>, ApiError> {
    s.require_audit_ok()?;
    let now = s.clock.wall_ms();
    let mut tx = s.store.begin().await?;
    let m = machines::get(&mut tx, MachineId(id))
        .await?
        .ok_or_else(ApiError::not_found)?;
    let touched = match b.device_id {
        Some(dev) => assign(&mut tx, &o, &m, DeviceId(dev), now).await?,
        None => unassign(&mut tx, &o, &m, now).await?,
    };
    let m = machines::get(&mut tx, MachineId(id))
        .await?
        .ok_or_else(ApiError::not_found)?;
    tx.commit().await?;
    for d in touched {
        s.supervisor.reload(d).await?;
    }
    Ok(Json(m))
}

/// Puts `device` on machine `m`, closing the machine's previous assignment (plug replaced).
/// Returns the devices whose pollers must reload.
pub async fn assign(
    tx: &mut Tx,
    o: &Owner,
    m: &Machine,
    device: DeviceId,
    now: i64,
) -> Result<Vec<DeviceId>, ApiError> {
    let d = devices::get(tx, device)
        .await?
        .ok_or_else(|| ApiError::invalid("device_id", "no such device"))?;
    if d.shop_id != m.shop_id {
        return Err(ApiError::invalid(
            "device_id",
            "the device belongs to another shop",
        ));
    }
    if let Some((_, other)) = machines::open_for_device(tx, device).await? {
        if other == m.id {
            return Ok(vec![]);
        }
        return Err(ApiError::conflict(
            "device_assigned_elsewhere",
            "the device is assigned to another machine; unassign it first",
        ));
    }
    let shop = ShopId(m.shop_id);
    let mut touched = vec![device];
    let mut data = Map::new();
    if let Some((row, old)) = machines::open_for_machine(tx, MachineId(m.id)).await? {
        machines::close(tx, row, now).await?;
        touched.push(DeviceId(old));
        data.insert("replaced_device_id".into(), json!(old));
    }
    let row = machines::open(tx, shop, MachineId(m.id), device, now).await?;
    data.insert("machine_id".into(), json!(m.id));
    data.insert("device_id".into(), json!(device.0));
    audit::append(
        tx,
        now,
        audit_entry(
            o,
            Some(shop),
            "assignment",
            row,
            "assign",
            Value::Object(data),
        ),
    )
    .await?;
    Ok(touched)
}

async fn unassign(
    tx: &mut Tx,
    o: &Owner,
    m: &Machine,
    now: i64,
) -> Result<Vec<DeviceId>, ApiError> {
    let Some((row, dev)) = machines::open_for_machine(tx, MachineId(m.id)).await? else {
        return Ok(vec![]);
    };
    machines::close(tx, row, now).await?;
    let data = json!({ "machine_id": m.id, "device_id": dev });
    let shop = Some(ShopId(m.shop_id));
    audit::append(
        tx,
        now,
        audit_entry(o, shop, "assignment", row, "unassign", data),
    )
    .await?;
    Ok(vec![DeviceId(dev)])
}
