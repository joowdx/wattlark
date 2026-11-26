//! HTTP API (contracts/http-api.md): router, shared state, JSON errors.

use std::ops::Deref;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use axum::extract::rejection::JsonRejection;
use axum::extract::{FromRequest, Request};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tokio::sync::watch;
use wattlark_drivers::DriverRegistry;

use crate::auth::LoginLimiter;
use crate::secrets::MasterKey;
use crate::store::Store;
use crate::time::SharedClock;
use crate::writer::WriterHandle;

pub mod auth;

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
