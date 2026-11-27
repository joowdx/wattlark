//! Devices (contracts/http-api.md "Devices and discovery").

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use wattlark_core::{AccountId, DeviceId, Mac, MachineId, ShopId};

use super::{ApiError, ApiJson, ApiPath, AppState, audit_entry};
use crate::auth::Owner;
use crate::store::devices::{self, Device, NewDevice};
use crate::store::events::{self, NewEvent};
use crate::store::{accounts, audit, machines};
use wattlark_core::witness::EventKind;

pub async fn list(
    State(s): State<AppState>,
    _o: Owner,
    ApiPath(shop): ApiPath<i64>,
) -> Result<Json<Vec<Device>>, ApiError> {
    super::shops::require(&s, ShopId(shop)).await?;
    Ok(Json(devices::list(s.store.reader(), ShopId(shop)).await?))
}

#[derive(Deserialize)]
pub struct NewDeviceBody {
    mac: String,
    driver: String,
    account_id: i64,
    ip: Option<String>,
    machine_id: Option<i64>,
}

pub async fn create(
    State(s): State<AppState>,
    o: Owner,
    ApiPath(shop_id): ApiPath<i64>,
    ApiJson(b): ApiJson<NewDeviceBody>,
) -> Result<(StatusCode, Json<Device>), ApiError> {
    s.require_audit_ok()?;
    let shop = ShopId(shop_id);
    let mac: Mac = b
        .mac
        .parse()
        .map_err(|_| ApiError::invalid("mac", "not a MAC address"))?;
    if let Some(ip) = &b.ip
        && ip.parse::<std::net::IpAddr>().is_err()
    {
        return Err(ApiError::invalid("ip", "not an IP address"));
    }
    let Some(spec) = s.registry.spec(&b.driver) else {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "unsupported_driver",
            format!("no driver named {:?}", b.driver),
        ));
    };
    let vendor = spec.vendor;
    super::shops::require(&s, shop).await?;
    let found = s.scans.found(shop, &mac);
    let model = found.as_ref().map(|f| f.model.clone());
    let ip = b.ip.clone().or_else(|| found.map(|f| f.ip));

    let now = s.clock.wall_ms();
    let mut tx = s.store.begin().await?;
    let account = accounts::get(&mut tx, AccountId(b.account_id))
        .await?
        .filter(|a| a.shop_id == shop_id)
        .ok_or_else(|| ApiError::invalid("account_id", "no such account in this shop"))?;
    if account.vendor != vendor {
        return Err(ApiError::invalid(
            "account_id",
            "the account is for another vendor",
        ));
    }
    let machine = match b.machine_id {
        Some(m) => Some(
            machines::get(&mut tx, MachineId(m))
                .await?
                .filter(|m| m.shop_id == shop_id)
                .ok_or_else(|| ApiError::invalid("machine_id", "no such machine in this shop"))?,
        ),
        None => None,
    };
    if devices::by_mac(&mut tx, &mac).await?.is_some() {
        return Err(mac_taken());
    }
    let id = devices::create(
        &mut tx,
        NewDevice {
            shop,
            mac: &mac,
            driver: &b.driver,
            account: AccountId(account.id),
            model: model.as_deref(),
            ip: ip.as_deref(),
        },
        now,
    )
    .await
    .map_err(|e| {
        if super::is_unique(&e, "devices.mac") {
            mac_taken()
        } else {
            e.into()
        }
    })?;
    let mut touched = vec![id];
    let mut data = Map::new();
    data.insert("mac".into(), json!(mac.to_string()));
    data.insert("driver".into(), json!(b.driver));
    data.insert("account_id".into(), json!(account.id));
    data.insert("ip".into(), json!(ip));
    data.insert("model".into(), json!(model));
    if let Some(m) = &machine {
        // The assignment row is part of this registration and audited with it.
        if let Some((row, old)) = machines::open_for_machine(&mut tx, MachineId(m.id)).await? {
            machines::close(&mut tx, row, now).await?;
            touched.push(DeviceId(old));
            data.insert("replaced_device_id".into(), json!(old));
        }
        machines::open(&mut tx, shop, MachineId(m.id), id, now).await?;
        data.insert("machine_id".into(), json!(m.id));
    }
    audit::append(
        &mut tx,
        now,
        audit_entry(
            &o,
            Some(shop),
            "device",
            id.0,
            "create",
            Value::Object(data),
        ),
    )
    .await?;
    let device = devices::get(&mut tx, id).await?.expect("just inserted");
    tx.commit().await?;
    for d in touched {
        s.supervisor.reload(d).await?;
    }
    Ok((StatusCode::CREATED, Json(device)))
}

fn mac_taken() -> ApiError {
    ApiError::conflict("mac_taken", "a device with this MAC is already registered")
}

pub async fn enable(
    State(s): State<AppState>,
    o: Owner,
    ApiPath(id): ApiPath<i64>,
) -> Result<Json<Device>, ApiError> {
    set_enabled(&s, &o, DeviceId(id), true).await
}

pub async fn disable(
    State(s): State<AppState>,
    o: Owner,
    ApiPath(id): ApiPath<i64>,
) -> Result<Json<Device>, ApiError> {
    set_enabled(&s, &o, DeviceId(id), false).await
}

/// Enables or disables a device (FR-014): the change, a `device_enabled`/`device_disabled` event
/// naming the owner, and an audit entry, in one transaction. A disabled device's poller is
/// stopped first and its open events are closed. Asking for the current state changes nothing.
async fn set_enabled(
    s: &AppState,
    o: &Owner,
    id: DeviceId,
    enabled: bool,
) -> Result<Json<Device>, ApiError> {
    s.require_audit_ok()?;
    let current = {
        let mut conn = s.store.reader().acquire().await?;
        devices::get(&mut conn, id)
            .await?
            .ok_or_else(ApiError::not_found)?
    };
    if current.enabled == enabled {
        return Ok(Json(current));
    }
    if !enabled {
        // Nothing the poller was doing may land after the device is disabled.
        s.supervisor.stop(id).await;
        s.writer.flush().await.map_err(|_| {
            ApiError::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal",
                "internal error",
            )
        })?;
    }
    let result = write_enabled(s, o, id, enabled).await;
    // Start the poller again (enabled, or the change failed) or leave it stopped.
    s.supervisor.reload(id).await?;
    let device = result?;
    if !enabled {
        s.supervisor.live().announce(
            id,
            crate::state::DeviceLive {
                shop: ShopId(device.shop_id),
                machine: device.machine_id.map(MachineId),
                state: crate::state::PollState::Disabled,
                gap_cause: None,
                since_ms: s.clock.wall_ms(),
                ip: device.last_ip.clone(),
                last_reading: None,
                tick_mono: i64::MIN,
            },
        );
    }
    Ok(Json(device))
}

async fn write_enabled(
    s: &AppState,
    o: &Owner,
    id: DeviceId,
    enabled: bool,
) -> Result<Device, ApiError> {
    let now = s.clock.wall_ms();
    let mut tx = s.store.begin().await?;
    let d = devices::get(&mut tx, id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    let shop = ShopId(d.shop_id);
    devices::set_enabled(&mut tx, id, enabled).await?;
    let (kind, action, detail) = if enabled {
        (EventKind::DeviceEnabled, "enable", "enabled by the owner")
    } else {
        let closed = events::close_open_for_device(&mut tx, id, now, "device disabled").await?;
        let detail = if closed > 0 {
            "disabled by the owner; open events closed"
        } else {
            "disabled by the owner"
        };
        (EventKind::DeviceDisabled, "disable", detail)
    };
    let mut e = NewEvent::device(shop, id, d.machine_id.map(MachineId), kind, None, now);
    e.ended_ms = Some(now);
    e.detail = detail.into();
    e.actor_user_id = Some(o.id());
    events::insert(&mut tx, &e).await?;
    audit::append(
        &mut tx,
        now,
        audit_entry(
            o,
            Some(shop),
            "device",
            id.0,
            action,
            json!({ "enabled": enabled }),
        ),
    )
    .await?;
    let device = devices::get(&mut tx, id).await?.expect("exists");
    tx.commit().await?;
    Ok(device)
}
