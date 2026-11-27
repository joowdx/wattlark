//! The screens are clients of the API, in process (005 research R2): every call goes through
//! `api::router` with the browser's session cookie and peer address, so every rule the API
//! enforces applies to the screens too (FR-020).

use std::collections::BTreeMap;
use std::net::SocketAddr;

use axum::Router;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{HeaderValue, Method, Request, StatusCode, header};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use tower::ServiceExt;

/// A refused or failed API call.
#[derive(Debug, Clone)]
pub struct ApiErr {
    pub status: StatusCode,
    pub code: String,
    pub message: String,
    /// Field name → message, for `400 invalid`.
    pub fields: BTreeMap<String, String>,
}

impl ApiErr {
    pub fn internal(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            code: "internal".into(),
            message: message.into(),
            fields: BTreeMap::new(),
        }
    }

    /// A refusal made by the screens before calling the API (data-model.md "Validation done in
    /// the UI").
    pub fn field(name: &str, message: impl Into<String>) -> Self {
        let message = message.into();
        Self {
            status: StatusCode::BAD_REQUEST,
            code: "invalid".into(),
            fields: BTreeMap::from([(name.to_string(), message.clone())]),
            message,
        }
    }

    pub fn is_server_fault(&self) -> bool {
        self.status.is_server_error()
    }
}

/// A successful API answer.
pub struct Reply {
    pub status: StatusCode,
    pub body: Value,
    /// The session cookie set by setup, login and logout, passed on to the browser.
    pub set_cookie: Option<HeaderValue>,
}

impl Reply {
    pub fn json<T: DeserializeOwned>(self) -> Result<T, ApiErr> {
        serde_json::from_value(self.body)
            .map_err(|e| ApiErr::internal(format!("unexpected API answer: {e}")))
    }
}

/// `user` from `/api/me`.
#[derive(Debug, Clone, Deserialize)]
pub struct Me {
    pub id: i64,
    pub login: String,
}

#[derive(Clone)]
pub struct Api {
    router: Router,
    cookie: Option<HeaderValue>,
    peer: SocketAddr,
}

impl Api {
    pub fn new(router: Router, cookie: Option<HeaderValue>, peer: SocketAddr) -> Self {
        Self {
            router,
            cookie,
            peer,
        }
    }

    pub fn peer(&self) -> SocketAddr {
        self.peer
    }

    pub async fn send(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> Result<Reply, ApiErr> {
        let mut req = Request::builder().method(method).uri(path);
        if let Some(c) = &self.cookie {
            req = req.header(header::COOKIE, c.clone());
        }
        let body = match body {
            Some(v) => {
                req = req.header(header::CONTENT_TYPE, "application/json");
                Body::from(v.to_string())
            }
            None => Body::empty(),
        };
        let mut req = req
            .body(body)
            .map_err(|e| ApiErr::internal(e.to_string()))?;
        req.extensions_mut().insert(ConnectInfo(self.peer));
        let res = match self.router.clone().oneshot(req).await {
            Ok(r) => r,
            Err(never) => match never {},
        };
        let status = res.status();
        let set_cookie = res.headers().get(header::SET_COOKIE).cloned();
        // API answers are small JSON documents; 16 MiB is far above any of them.
        let bytes = axum::body::to_bytes(res.into_body(), 16 << 20)
            .await
            .map_err(|e| ApiErr::internal(e.to_string()))?;
        let body: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        if status.is_success() {
            return Ok(Reply {
                status,
                body,
                set_cookie,
            });
        }
        let text = |k: &str| body[k].as_str().unwrap_or_default().to_string();
        let fields = body["fields"]
            .as_object()
            .map(|o| {
                o.iter()
                    .map(|(k, v)| (k.clone(), v.as_str().unwrap_or_default().to_string()))
                    .collect()
            })
            .unwrap_or_default();
        Err(ApiErr {
            status,
            code: text("error"),
            message: text("message"),
            fields,
        })
    }

    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, ApiErr> {
        self.send(Method::GET, path, None).await?.json()
    }

    pub async fn post<T: DeserializeOwned>(&self, path: &str, body: Value) -> Result<T, ApiErr> {
        self.send(Method::POST, path, Some(body)).await?.json()
    }

    pub async fn patch<T: DeserializeOwned>(&self, path: &str, body: Value) -> Result<T, ApiErr> {
        self.send(Method::PATCH, path, Some(body)).await?.json()
    }

    pub async fn put<T: DeserializeOwned>(&self, path: &str, body: Value) -> Result<T, ApiErr> {
        self.send(Method::PUT, path, Some(body)).await?.json()
    }

    /// The signed-in owner, or `None` when the browser has no valid session.
    pub async fn me(&self) -> Result<Option<Me>, ApiErr> {
        #[derive(Deserialize)]
        struct R {
            user: Me,
        }
        match self.get::<R>("/api/me").await {
            Ok(r) => Ok(Some(r.user)),
            Err(e) if e.status == StatusCode::UNAUTHORIZED => Ok(None),
            Err(e) => Err(e),
        }
    }
}
