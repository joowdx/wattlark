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
use crate::store::{accounts, audit, machines};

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
