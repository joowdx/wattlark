//! `POST /shops/{id}/scan`: LAN discovery for one account's vendor (FR-011, research.md R4).

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::time::Duration;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use wattlark_core::{AccountId, Mac, ShopId};
use wattlark_drivers::{Credentials, DriverError, Found};

use super::{ApiError, ApiJson, ApiPath, AppState};
use crate::auth::Owner;
use crate::store::{accounts, devices};

pub const BROADCAST: &str = "255.255.255.255";

/// Latest scan result per shop, and which shops are scanning now.
#[derive(Default)]
pub struct Scans {
    results: Mutex<HashMap<ShopId, Vec<Found>>>,
    running: Mutex<HashSet<ShopId>>,
}

impl Scans {
    /// The plug with this MAC in the shop's latest scan, if any.
    pub fn found(&self, shop: ShopId, mac: &Mac) -> Option<Found> {
        let r = self.results.lock().unwrap_or_else(|e| e.into_inner());
        r.get(&shop)?.iter().find(|f| &f.mac == mac).cloned()
    }

    fn begin(&self, shop: ShopId) -> Option<RunningScan<'_>> {
        // Release the lock before building the guard: a guard dropped while it is held would
        // deadlock in its Drop.
        let started = self
            .running
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(shop);
        started.then(|| RunningScan { scans: self, shop })
    }
}

struct RunningScan<'a> {
    scans: &'a Scans,
    shop: ShopId,
}

impl Drop for RunningScan<'_> {
    fn drop(&mut self) {
        self.scans
            .running
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&self.shop);
    }
}

#[derive(Deserialize)]
pub struct ScanBody {
    account_id: i64,
    timeout_s: Option<u64>,
    /// Where discovery is sent: a broadcast address, or one plug's IP (research.md R4).
    target: Option<String>,
}

#[derive(Serialize)]
pub struct FoundOut {
    mac: String,
    ip: String,
    model: String,
    driver: Option<&'static str>,
    registered_device_id: Option<i64>,
}

pub async fn scan(
    State(s): State<AppState>,
    _o: Owner,
    ApiPath(shop_id): ApiPath<i64>,
    ApiJson(b): ApiJson<ScanBody>,
) -> Result<Json<Vec<FoundOut>>, ApiError> {
    let shop = ShopId(shop_id);
    let timeout_s = b.timeout_s.unwrap_or(5);
    if !(1..=60).contains(&timeout_s) {
        return Err(ApiError::invalid("timeout_s", "must be 1–60 seconds"));
    }
    let target = match &b.target {
        None => BROADCAST.to_string(),
        Some(t) => t
            .trim()
            .parse::<std::net::Ipv4Addr>()
            .map_err(|_| ApiError::invalid("target", "must be an IPv4 address"))?
            .to_string(),
    };
    super::shops::require(&s, shop).await?;
    let account = {
        let mut conn = s.store.reader().acquire().await?;
        accounts::get(&mut conn, AccountId(b.account_id))
            .await?
            .filter(|a| a.shop_id == shop_id)
            .ok_or_else(|| ApiError::invalid("account_id", "no such account in this shop"))?
    };
    let Some((login, password)) =
        accounts::credentials(s.store.reader(), &s.key, AccountId(account.id)).await?
    else {
        return Err(ApiError::not_found());
    };
    let password = password.map_err(|_| {
        ApiError::invalid(
            "account_id",
            "the stored password cannot be decrypted; set it again",
        )
    })?;
    let Some(discoverer) = s.registry.vendor_discoverer(&account.vendor) else {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "unsupported_driver",
            "no discovery for this vendor",
        ));
    };
    let Some(_running) = s.scans.begin(shop) else {
        return Err(ApiError::conflict(
            "scan_running",
            "a scan of this shop is already running",
        ));
    };
    let credentials = Credentials { login, password };
    let found = discoverer
        .discover(&target, &credentials, Duration::from_secs(timeout_s))
        .await
        .map_err(|e| match e {
            // Every plug that answered refused the password (005 research R13).
            DriverError::Auth => ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "password_refused",
                "the plugs refused this account's password",
            ),
            e => ApiError::new(StatusCode::BAD_GATEWAY, "scan_failed", e.to_string()),
        })?;
    let mut out = Vec::with_capacity(found.len());
    {
        let mut conn = s.store.reader().acquire().await?;
        for f in &found {
            out.push(FoundOut {
                mac: f.mac.to_string(),
                ip: f.ip.clone(),
                model: f.model.clone(),
                driver: s.registry.driver_for_model(&account.vendor, &f.model),
                registered_device_id: devices::by_mac(&mut conn, &f.mac).await?.map(|d| d.id),
            });
        }
    }
    s.scans
        .results
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(shop, found);
    Ok(Json(out))
}
