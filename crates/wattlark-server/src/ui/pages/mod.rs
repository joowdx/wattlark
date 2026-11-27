//! Shared page plumbing: who is signed in, the layout around every page, form re-rendering and
//! the mapping of API refusals to pages (005 contracts/ui-routes.md "Conventions").

use std::collections::BTreeMap;
use std::net::SocketAddr;

use askama::Template;
use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::request::Parts;
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use super::Ui;
use super::assets::asset_url;
use super::client::{Api, ApiErr, Me};
use super::labels;

pub mod accounts;
pub mod auth;
pub mod events;
pub mod machines;
pub mod plugs;
pub mod shops;
pub mod status;
pub mod system;

/// A browser with no `ConnectInfo` (never the case behind the real listener) is treated as
/// remote, so the loopback-only setup rule cannot be bypassed.
const UNKNOWN_PEER: SocketAddr = SocketAddr::new(
    std::net::IpAddr::V4(std::net::Ipv4Addr::new(192, 0, 2, 1)),
    0,
);

const CSP: &str = "default-src 'self'; style-src 'self'; script-src 'self'; connect-src 'self'; \
                   img-src 'self' data:; frame-ancestors 'none'";

/// Every page route; `ui::router` adds the CSRF guard and the state.
pub fn routes() -> axum::Router<Ui> {
    use axum::routing::{get, post};
    axum::Router::new()
        .route("/", get(auth::root))
        .route("/login", get(auth::login_form).post(auth::login))
        .route("/logout", post(auth::logout))
        .route("/setup", get(auth::setup_form).post(auth::setup))
        .route("/shops/new", get(shops::new_form))
        .route("/shops", post(shops::create))
        .route("/shops/{id}/status", get(status::page))
        .route(
            "/shops/{id}/machines",
            get(machines::page).post(machines::create),
        )
        .route(
            "/shops/{id}/accounts",
            get(accounts::page).post(accounts::create),
        )
        .route("/machines/{id}", post(machines::update))
        .route("/machines/{id}/plug", post(machines::set_plug))
        .route("/accounts/{id}/password", post(accounts::set_password))
        .route("/plugs/{id}/enable", post(plugs::enable))
        .route("/plugs/{id}/disable", post(plugs::disable))
        .route(
            "/shops/{id}/settings",
            get(shops::settings).post(shops::save_settings),
        )
        .route("/shops/{id}/plugs", get(plugs::page).post(plugs::register))
        .route("/shops/{id}/events", get(events::page))
        .route("/system", get(system::page))
        .route("/system/verify", post(system::verify))
        .route("/shops/{id}/scan", post(plugs::scan))
}

// ---- Responses ----

pub fn html(status: StatusCode, body: String) -> Response {
    (
        status,
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("text/html; charset=utf-8"),
            ),
            (header::CACHE_CONTROL, HeaderValue::from_static("no-store")),
            (
                header::CONTENT_SECURITY_POLICY,
                HeaderValue::from_static(CSP),
            ),
            (
                header::X_CONTENT_TYPE_OPTIONS,
                HeaderValue::from_static("nosniff"),
            ),
        ],
        body,
    )
        .into_response()
}

pub fn render<T: Template>(status: StatusCode, page: &T) -> Response {
    match page.render() {
        Ok(body) => html(status, body),
        Err(e) => {
            tracing::error!(error = %e, "template render failed");
            html(
                StatusCode::INTERNAL_SERVER_ERROR,
                "<!doctype html><title>Error</title><p>Something went wrong on the server.".into(),
            )
        }
    }
}

/// `303 See Other`; the target is always a path on this server.
pub fn see_other(location: &str) -> Response {
    let loc = HeaderValue::from_str(location).unwrap_or(HeaderValue::from_static("/"));
    (
        StatusCode::SEE_OTHER,
        [
            (header::LOCATION, loc),
            (header::CACHE_CONTROL, HeaderValue::from_static("no-store")),
        ],
    )
        .into_response()
}

/// A local path to return to after signing in, or `/` (005 research R7).
pub fn safe_next(next: &str) -> &str {
    let ok = next.starts_with('/')
        && !next.starts_with("//")
        && !next.starts_with("/\\")
        && !next.chars().any(char::is_control);
    if ok { next } else { "/" }
}

/// Percent-encodes everything but unreserved characters and `/`.
pub fn encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~/".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[derive(Template)]
#[template(path = "error.html")]
pub struct ErrorPage {
    pub l: Layout,
    pub heading: String,
    pub message: String,
}

pub fn error_page(status: StatusCode, heading: &str, message: &str) -> Response {
    render(
        status,
        &ErrorPage {
            l: Layout::bare(heading),
            heading: heading.into(),
            message: message.into(),
        },
    )
}

pub fn not_found() -> Response {
    error_page(
        StatusCode::NOT_FOUND,
        "Not found",
        "That page or item does not exist.",
    )
}

/// An API refusal the page has no form for: sign-in, not found, or an error page. API `5xx`
/// becomes `500`.
pub fn fail(e: ApiErr) -> Response {
    match e.status {
        StatusCode::UNAUTHORIZED => see_other("/login"),
        StatusCode::NOT_FOUND => not_found(),
        StatusCode::SERVICE_UNAVAILABLE if e.code == "audit_broken" => error_page(
            StatusCode::SERVICE_UNAVAILABLE,
            "Refused",
            labels::error(&e.code),
        ),
        s if s.is_server_error() => {
            if e.code == "internal" {
                tracing::error!(message = %e.message, "API call failed");
            }
            error_page(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Server error",
                labels::error(&e.code),
            )
        }
        s => error_page(s, "Refused", &alert_text(&e)),
    }
}

pub fn alert_text(e: &ApiErr) -> String {
    if e.code == "invalid" && e.fields.is_empty() && !e.message.is_empty() {
        format!("Not valid: {}.", e.message)
    } else {
        labels::error(&e.code).into()
    }
}

// ---- Who is asking ----

fn api_for(parts: &Parts, ui: &Ui) -> Api {
    let peer = parts
        .extensions
        .get::<ConnectInfo<SocketAddr>>()
        .map_or(UNKNOWN_PEER, |c| c.0);
    Api::new(
        ui.api.clone(),
        parts.headers.get(header::COOKIE).cloned(),
        peer,
    )
}

/// Any visitor (sign-in and setup pages).
pub struct Visitor {
    pub ui: Ui,
    pub api: Api,
}

impl FromRequestParts<Ui> for Visitor {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, ui: &Ui) -> Result<Self, Response> {
        Ok(Self {
            ui: ui.clone(),
            api: api_for(parts, ui),
        })
    }
}

/// The signed-in owner. Without a session: `GET` → `/login?next=…`, `POST` → `/login`. No owner
/// yet → `/setup`.
pub struct Ctx {
    pub ui: Ui,
    pub api: Api,
    pub me: Me,
}

impl FromRequestParts<Ui> for Ctx {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, ui: &Ui) -> Result<Self, Response> {
        if !*ui.app.owner_ready.borrow() {
            return Err(see_other("/setup"));
        }
        let api = api_for(parts, ui);
        match api.me().await {
            Ok(Some(me)) => Ok(Self {
                ui: ui.clone(),
                api,
                me,
            }),
            Ok(None) if parts.method == Method::GET => {
                let here = parts
                    .uri
                    .path_and_query()
                    .map_or("/", |p| p.as_str())
                    .to_string();
                Err(see_other(&format!("/login?next={}", encode(&here))))
            }
            Ok(None) => Err(see_other("/login")),
            Err(e) => Err(fail(e)),
        }
    }
}

// ---- API shapes the layout needs ----

#[derive(Debug, Clone, Deserialize)]
pub struct Shop {
    pub id: i64,
    pub name: String,
    pub time_zone: String,
    pub gap_threshold_s: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Machine {
    pub id: i64,
    pub name: String,
    pub kind: String,
    pub active: bool,
    pub device_id: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Device {
    pub id: i64,
    pub shop_id: i64,
    pub mac: String,
    pub driver: String,
    pub model: Option<String>,
    pub account_id: i64,
    pub last_ip: Option<String>,
    pub enabled: bool,
    pub machine_id: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Account {
    pub id: i64,
    pub shop_id: i64,
    pub vendor: String,
    pub login: String,
    pub status: String,
    pub password_set_ms: i64,
}

/// One `<option>`.
pub struct Opt {
    pub value: String,
    pub label: String,
    pub selected: bool,
}

impl Opt {
    pub fn new(value: impl Into<String>, label: impl Into<String>, current: &str) -> Self {
        let value = value.into();
        let selected = value == current;
        Self {
            value,
            label: label.into(),
            selected,
        }
    }
}

/// `ms` as a local date and time in the shop's zone.
pub fn local_time(ms: i64, zone: &str) -> String {
    super::time::fmt_in_zone(ms, super::time::zone(zone))
}

/// An optional id from a form field: empty → `None`; not a number → a field error.
pub fn form_id(name: &str, v: &str) -> Result<Option<i64>, ApiErr> {
    let v = v.trim();
    if v.is_empty() {
        return Ok(None);
    }
    v.parse()
        .map(Some)
        .map_err(|_| ApiErr::field(name, "Choose one of the listed items."))
}

// ---- Layout ----

pub struct Link {
    pub href: String,
    pub label: String,
    pub current: bool,
}

/// Everything `layout.html` shows around a page.
pub struct Layout {
    pub title: String,
    pub css: String,
    pub js: String,
    pub signed_in: bool,
    pub user: String,
    pub has_shop: bool,
    pub shop_id: i64,
    pub shop_name: String,
    pub shop_zone: String,
    pub shops: Vec<Link>,
    pub nav: Vec<Link>,
    /// Empty when storage is fine.
    pub storage_low: String,
    pub audit_broken: bool,
}

const SHOP_SECTIONS: [(&str, &str); 6] = [
    ("status", "Status"),
    ("machines", "Machines"),
    ("plugs", "Plugs"),
    ("accounts", "Accounts"),
    ("events", "Events"),
    ("settings", "Settings"),
];

impl Layout {
    /// For pages shown without a session (sign-in, setup, errors).
    pub fn bare(title: &str) -> Self {
        Self {
            title: title.into(),
            css: asset_url("ui.css"),
            js: asset_url("ui.js"),
            signed_in: false,
            user: String::new(),
            has_shop: false,
            shop_id: 0,
            shop_name: String::new(),
            shop_zone: String::new(),
            shops: Vec::new(),
            nav: Vec::new(),
            storage_low: String::new(),
            audit_broken: false,
        }
    }

    /// The layout for a signed-in page. `shop` is the shop the page is about (`None` for
    /// pages outside a shop); an unknown shop is a not-found page. `section` marks the current
    /// nav entry.
    // The error is the page to send instead (an axum `Response`), returned at most once per request.
    #[allow(clippy::result_large_err)]
    pub async fn build(
        ctx: &Ctx,
        title: &str,
        shop: Option<i64>,
        section: &str,
    ) -> Result<(Self, Option<Shop>), Response> {
        let shops: Vec<Shop> = ctx.api.get("/api/shops").await.map_err(fail)?;
        let current = match shop {
            Some(id) => Some(
                shops
                    .iter()
                    .find(|s| s.id == id)
                    .cloned()
                    .ok_or_else(not_found)?,
            ),
            None => None,
        };
        let shop_section = if SHOP_SECTIONS.iter().any(|(s, _)| *s == section) {
            section
        } else {
            "status"
        };
        let mut l = Self::bare(title);
        l.signed_in = true;
        l.user = ctx.me.login.clone();
        l.shops = shops
            .iter()
            .map(|s| Link {
                href: format!("/shops/{}/{shop_section}", s.id),
                label: s.name.clone(),
                current: Some(s.id) == shop,
            })
            .collect();
        if let Some(s) = &current {
            l.has_shop = true;
            l.shop_id = s.id;
            l.shop_name = s.name.clone();
            l.shop_zone = s.time_zone.clone();
            l.nav = SHOP_SECTIONS
                .iter()
                .map(|(key, label)| Link {
                    href: format!("/shops/{}/{key}", s.id),
                    label: (*label).into(),
                    current: *key == section,
                })
                .collect();
        }
        l.nav.push(Link {
            href: "/system".into(),
            label: "System".into(),
            current: section == "system",
        });
        let storage = *ctx.ui.app.storage.read().unwrap_or_else(|e| e.into_inner());
        if let Some(st) = storage.filter(|s| s.low) {
            l.storage_low = match st.days_left {
                Some(d) => format!(
                    "Storage is running low: about {} days of readings still fit on the disk.",
                    d.floor().max(0.0)
                ),
                None => "Storage is running low.".into(),
            };
        }
        l.audit_broken = !ctx.ui.app.audit_ok();
        Ok((l, current))
    }
}

// ---- Forms ----

/// A submitted form to show again after a refusal (005 data-model.md). `T` never holds a
/// password, so a password is never re-filled.
pub struct FormState<T> {
    pub values: T,
    pub fields: BTreeMap<String, String>,
    /// Empty when there is nothing to say.
    pub alert: String,
    pub status: StatusCode,
}

impl<T: Default> Default for FormState<T> {
    fn default() -> Self {
        Self {
            values: T::default(),
            fields: BTreeMap::new(),
            alert: String::new(),
            status: StatusCode::OK,
        }
    }
}

impl<T> FormState<T> {
    pub fn refused(values: T, e: &ApiErr) -> Self {
        Self {
            values,
            fields: e.fields.clone(),
            alert: alert_text(e),
            status: e.status,
        }
    }

    /// The error beside field `name`, or empty.
    pub fn err(&self, name: &str) -> &str {
        self.fields.get(name).map_or("", String::as_str)
    }

    pub fn has(&self, name: &str) -> bool {
        self.fields.contains_key(name)
    }
}

/// What a write handler does with an API error: `4xx` (other than `401`/`404`) and a refusal
/// because the change history is broken re-render the form with the reason; everything else
/// goes through [`fail`].
pub fn re_render(e: &ApiErr) -> bool {
    (e.status.is_client_error()
        && e.status != StatusCode::UNAUTHORIZED
        && e.status != StatusCode::NOT_FOUND)
        || e.code == "audit_broken"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_must_be_a_local_path() {
        assert_eq!(safe_next("/shops/1/status?x=1"), "/shops/1/status?x=1");
        for bad in ["//evil", "/\\evil", "http://x", "", "evil", "/a\nb"] {
            assert_eq!(safe_next(bad), "/", "{bad:?}");
        }
    }

    #[test]
    fn encode_keeps_paths_readable() {
        assert_eq!(
            encode("/shops/1/events?kind=gap&x=a b"),
            "/shops/1/events%3Fkind%3Dgap%26x%3Da%20b"
        );
    }
}
