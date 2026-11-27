//! Vendor accounts (contracts/http-api.md "Vendor accounts"). Responses carry exactly
//! `{id, shop_id, vendor, login, status, password_set_ms}` — never the password (FR-006).

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use serde::Deserialize;
use serde_json::json;
use wattlark_core::{AccountId, Secret, ShopId};

use super::{ApiError, ApiJson, ApiPath, AppState, audit_entry, unique};
use crate::auth::Owner;
use crate::store::accounts::{self, Account, VENDORS};
use crate::store::audit;

pub async fn list(
    State(s): State<AppState>,
    _o: Owner,
    ApiPath(shop): ApiPath<i64>,
) -> Result<Json<Vec<Account>>, ApiError> {
    super::shops::require(&s, ShopId(shop)).await?;
    Ok(Json(accounts::list(s.store.reader(), ShopId(shop)).await?))
}

#[derive(Deserialize)]
pub struct NewAccount {
    vendor: String,
    login: String,
    password: Secret,
}

fn check_password(p: &Secret) -> Result<(), ApiError> {
    if p.expose().is_empty() {
        return Err(ApiError::invalid("password", "password must not be empty"));
    }
    Ok(())
}

pub async fn create(
    State(s): State<AppState>,
    o: Owner,
    ApiPath(shop): ApiPath<i64>,
    ApiJson(b): ApiJson<NewAccount>,
) -> Result<(StatusCode, Json<Account>), ApiError> {
    s.require_audit_ok()?;
    if !VENDORS.contains(&b.vendor.as_str()) {
        return Err(ApiError::invalid("vendor", "vendor must be tplink"));
    }
    let login = b.login.trim();
    if login.is_empty() || login.chars().count() > 254 {
        return Err(ApiError::invalid("login", "login must be 1–254 characters"));
    }
    check_password(&b.password)?;
    super::shops::require(&s, ShopId(shop)).await?;
    let now = s.clock.wall_ms();
    let mut tx = s.store.begin().await?;
    let a = accounts::create(
        &mut tx,
        &s.key,
        ShopId(shop),
        &b.vendor,
        login,
        &b.password,
        now,
    )
    .await
    .map_err(|e| {
        unique(
            e,
            "vendor_accounts.login",
            "login_taken",
            "this login is already added to this shop",
        )
    })?;
    let data = json!({ "vendor": a.vendor, "login": a.login, "password": "<set>" });
    audit::append(
        &mut tx,
        now,
        audit_entry(&o, Some(ShopId(shop)), "account", a.id, "create", data),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(a)))
}

#[derive(Deserialize)]
pub struct NewPassword {
    password: Secret,
}

pub async fn set_password(
    State(s): State<AppState>,
    o: Owner,
    ApiPath(id): ApiPath<i64>,
    ApiJson(b): ApiJson<NewPassword>,
) -> Result<Json<Account>, ApiError> {
    s.require_audit_ok()?;
    check_password(&b.password)?;
    let now = s.clock.wall_ms();
    let mut tx = s.store.begin().await?;
    let before = accounts::get(&mut tx, AccountId(id))
        .await?
        .ok_or_else(ApiError::not_found)?;
    let a = accounts::set_password(&mut tx, &s.key, AccountId(id), &b.password, now)
        .await?
        .ok_or_else(ApiError::not_found)?;
    let shop = Some(ShopId(before.shop_id));
    let data = json!({ "password": "<set>" });
    audit::append(
        &mut tx,
        now,
        audit_entry(&o, shop, "account", id, "set_password", data),
    )
    .await?;
    tx.commit().await?;
    s.supervisor.reload_account(AccountId(id)).await?;
    Ok(Json(a))
}
