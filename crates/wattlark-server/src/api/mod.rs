//! HTTP API (contracts/http-api.md): router, shared state, JSON errors.

use std::ops::Deref;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use axum::extract::rejection::JsonRejection;
use axum::extract::{FromRequest, FromRequestParts, Path, Request};
use axum::http::StatusCode;
use axum::http::request::Parts;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post, put};
use axum::{Json, Router};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tokio::sync::watch;
use wattlark_core::ShopId;
use wattlark_drivers::DriverRegistry;

use crate::auth::{LoginLimiter, Owner};
use crate::secrets::MasterKey;
use crate::store::Store;
use crate::store::audit::AuditWrite;
use crate::supervisor::Supervisor;
use crate::time::SharedClock;
use crate::writer::WriterHandle;

pub mod accounts;
pub mod auth;
pub mod devices;
pub mod events;
pub mod machines;
pub mod readings;
pub mod scan;
pub mod shops;
pub mod status;
pub mod system;

pub struct AppInner {
    pub store: Store,
    pub clock: SharedClock,
    pub key: MasterKey,
    pub registry: DriverRegistry,
    pub writer: WriterHandle,
    pub limiter: LoginLimiter,
    /// true once an owner exists (the server then also listens on WATTLARK_BIND).
    pub owner_ready: watch::Sender<bool>,
    /// false when the audit chain failed verification; config writes are refused.
    pub audit_ok: AtomicBool,
    pub supervisor: Supervisor,
    pub scans: scan::Scans,
    /// The heartbeat's schedule (tests wait on it).
    pub beat: crate::clock::Beat,
    pub free_space: Arc<dyn crate::retention::FreeSpace>,
    /// The latest storage estimate; `None` until the first check (005 data-model.md).
    pub storage: crate::retention::StorageCache,
}

#[derive(Clone)]
pub struct AppState(pub Arc<AppInner>);

impl Deref for AppState {
    type Target = AppInner;
    fn deref(&self) -> &AppInner {
        &self.0
    }
}

impl AppState {
    pub fn audit_ok(&self) -> bool {
        self.audit_ok.load(Ordering::SeqCst)
    }

    /// Refuses configuration writes while the audit chain is broken (research.md R10).
    pub fn require_audit_ok(&self) -> Result<(), ApiError> {
        if self.audit_ok() {
            Ok(())
        } else {
            Err(ApiError::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "audit_broken",
                "the audit log failed verification; configuration changes are refused",
            ))
        }
    }
}

pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/setup", post(auth::setup))
        .route("/login", post(auth::login))
        .route("/logout", post(auth::logout))
        .route("/me", get(auth::me))
        .route("/shops", get(shops::list).post(shops::create))
        .route("/shops/{id}", patch(shops::update))
        .route(
            "/shops/{id}/machines",
            get(machines::list).post(machines::create),
        )
        .route("/machines/{id}", patch(machines::update))
        .route("/machines/{id}/device", put(machines::set_device))
        .route(
            "/shops/{id}/accounts",
            get(accounts::list).post(accounts::create),
        )
        .route("/accounts/{id}/password", put(accounts::set_password))
        .route(
            "/shops/{id}/devices",
            get(devices::list).post(devices::create),
        )
        .route("/shops/{id}/scan", post(scan::scan))
        .route("/devices/{id}/enable", post(devices::enable))
        .route("/devices/{id}/disable", post(devices::disable))
        .route("/shops/{id}/status", get(status::status))
        .route("/shops/{id}/live", get(status::live))
        .route("/events", get(events::list))
        .route("/readings", get(readings::list))
        .route("/health", get(system::health))
        .route("/audit", get(system::audit_list))
        .route("/audit/verify", get(system::audit_verify))
        .method_not_allowed_fallback(method_not_allowed)
        .fallback(not_found);
    Router::new()
        .nest("/api", api)
        .fallback(not_found)
        .with_state(state)
}

async fn not_found() -> ApiError {
    ApiError::not_found()
}

async fn method_not_allowed() -> ApiError {
    ApiError::new(
        StatusCode::METHOD_NOT_ALLOWED,
        "method_not_allowed",
        "method not allowed",
    )
}

/// `{"error": code, "message": text, "fields"?: {...}}` (contracts/http-api.md Conventions).
#[derive(Debug)]
pub struct ApiError {
    pub status: StatusCode,
    pub code: &'static str,
    pub message: String,
    pub fields: Option<Value>,
}

impl ApiError {
    pub fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status,
            code,
            message: message.into(),
            fields: None,
        }
    }

    pub fn invalid(field: &str, message: impl Into<String>) -> Self {
        let message = message.into();
        Self {
            status: StatusCode::BAD_REQUEST,
            code: "invalid",
            fields: Some(json!({ field: message.clone() })),
            message,
        }
    }

    pub fn unauthenticated() -> Self {
        Self::new(StatusCode::UNAUTHORIZED, "unauthenticated", "log in first")
    }

    pub fn not_found() -> Self {
        Self::new(StatusCode::NOT_FOUND, "not_found", "not found")
    }

    pub fn conflict(code: &'static str, message: impl Into<String>) -> Self {
        Self::new(StatusCode::CONFLICT, code, message)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let mut body = json!({ "error": self.code, "message": self.message });
        if let Some(f) = self.fields {
            body["fields"] = f;
        }
        (self.status, Json(body)).into_response()
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(e: sqlx::Error) -> Self {
        tracing::error!(error = %e, "database error");
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "internal",
            "internal error",
        )
    }
}

/// JSON body extractor whose rejection is a `400 invalid` in our error shape.
pub struct ApiJson<T>(pub T);

impl<T: DeserializeOwned, S: Send + Sync> FromRequest<S> for ApiJson<T> {
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Self, ApiError> {
        match Json::<T>::from_request(req, state).await {
            Ok(Json(v)) => Ok(Self(v)),
            Err(e) => Err(rejection(e)),
        }
    }
}

fn rejection(e: JsonRejection) -> ApiError {
    // body_text names the field for missing/mistyped fields; it never echoes values.
    ApiError::new(StatusCode::BAD_REQUEST, "invalid", e.body_text())
}

/// Path extractor whose rejection is a `404 not_found` (ids that do not parse name nothing).
pub struct ApiPath<T>(pub T);

impl<T, S> FromRequestParts<S> for ApiPath<T>
where
    T: DeserializeOwned + Send,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        match Path::<T>::from_request_parts(parts, state).await {
            Ok(Path(v)) => Ok(Self(v)),
            Err(_) => Err(ApiError::not_found()),
        }
    }
}

/// An audit entry made by the logged-in owner.
pub fn audit_entry(
    o: &Owner,
    shop: Option<ShopId>,
    entity: &'static str,
    entity_id: i64,
    action: &'static str,
    data: Value,
) -> AuditWrite {
    AuditWrite {
        actor: Some(o.id()),
        shop,
        entity,
        entity_id,
        action,
        data,
    }
}

pub fn is_unique(e: &sqlx::Error, what: &str) -> bool {
    crate::store::is_unique_violation(e, what)
}

/// Maps a UNIQUE violation on `what` to `409 code`; anything else stays an internal error.
pub fn unique(e: sqlx::Error, what: &str, code: &'static str, message: &str) -> ApiError {
    if is_unique(&e, what) {
        ApiError::conflict(code, message)
    } else {
        e.into()
    }
}
