//! Shops (contracts/http-api.md "Shops and machines").

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use wattlark_core::ShopId;

use super::{ApiError, ApiJson, ApiPath, AppState, audit_entry, unique};
use crate::auth::Owner;
use crate::store::audit;
use crate::store::shops::{self, Shop, ShopInvalid};

fn invalid(e: ShopInvalid) -> ApiError {
    match e {
        ShopInvalid::Name => ApiError::invalid("name", "name must be 1–100 characters"),
        ShopInvalid::TimeZone => {
            ApiError::invalid("time_zone", "not an IANA time zone, e.g. Asia/Manila")
        }
        ShopInvalid::GapThreshold => ApiError::invalid("gap_threshold_s", "must be 5–300 seconds"),
    }
}

pub async fn list(State(s): State<AppState>, _o: Owner) -> Result<Json<Vec<Shop>>, ApiError> {
    Ok(Json(shops::list(s.store.reader()).await?))
}

#[derive(Deserialize)]
pub struct NewShop {
    name: String,
    time_zone: String,
}

pub async fn create(
    State(s): State<AppState>,
    o: Owner,
    ApiJson(b): ApiJson<NewShop>,
) -> Result<(StatusCode, Json<Shop>), ApiError> {
    s.require_audit_ok()?;
    shops::check_name(&b.name).map_err(invalid)?;
    shops::check_time_zone(&b.time_zone).map_err(invalid)?;
    let now = s.clock.wall_ms();
    let mut tx = s.store.begin().await?;
    let shop = shops::create(&mut tx, &b.name, &b.time_zone, now)
        .await
        .map_err(|e| {
            unique(
                e,
                "shops.name",
                "name_taken",
                "a shop with this name exists",
            )
        })?;
    let data = json!({ "name": shop.name, "time_zone": shop.time_zone });
    audit::append(
        &mut tx,
        now,
        audit_entry(&o, Some(ShopId(shop.id)), "shop", shop.id, "create", data),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(shop)))
}

#[derive(Deserialize)]
pub struct ShopPatch {
    name: Option<String>,
    time_zone: Option<String>,
    gap_threshold_s: Option<i64>,
}

pub async fn update(
    State(s): State<AppState>,
    o: Owner,
    ApiPath(id): ApiPath<i64>,
    ApiJson(b): ApiJson<ShopPatch>,
) -> Result<Json<Shop>, ApiError> {
    s.require_audit_ok()?;
    if let Some(n) = &b.name {
        shops::check_name(n).map_err(invalid)?;
    }
    if let Some(tz) = &b.time_zone {
        shops::check_time_zone(tz).map_err(invalid)?;
    }
    if let Some(g) = b.gap_threshold_s {
        shops::check_gap_threshold(g).map_err(invalid)?;
    }
    let now = s.clock.wall_ms();
    let mut tx = s.store.begin().await?;
    shops::get(&mut tx, ShopId(id))
        .await?
        .ok_or_else(ApiError::not_found)?;
    let shop = shops::update(
        &mut tx,
        ShopId(id),
        b.name.as_deref(),
        b.time_zone.as_deref(),
        b.gap_threshold_s,
    )
    .await
    .map_err(|e| {
        unique(
            e,
            "shops.name",
            "name_taken",
            "a shop with this name exists",
        )
    })?
    .ok_or_else(ApiError::not_found)?;
    let mut data = Map::new();
    if b.name.is_some() {
        data.insert("name".into(), json!(shop.name));
    }
    if b.time_zone.is_some() {
        data.insert("time_zone".into(), json!(shop.time_zone));
    }
    if let Some(g) = b.gap_threshold_s {
        data.insert("gap_threshold_s".into(), json!(g));
    }
    audit::append(
        &mut tx,
        now,
        audit_entry(
            &o,
            Some(ShopId(id)),
            "shop",
            id,
            "update",
            Value::Object(data),
        ),
    )
    .await?;
    tx.commit().await?;
    if b.gap_threshold_s.is_some() {
        for d in crate::store::devices::list(s.store.reader(), ShopId(id)).await? {
            s.supervisor.reload(wattlark_core::DeviceId(d.id)).await?;
        }
    }
    Ok(Json(shop))
}

/// 404 unless the shop exists.
pub async fn require(s: &AppState, id: ShopId) -> Result<Shop, ApiError> {
    let mut conn = s.store.reader().acquire().await?;
    shops::get(&mut conn, id)
        .await?
        .ok_or_else(ApiError::not_found)
}
