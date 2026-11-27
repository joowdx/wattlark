//! The system page (005 US5): storage, verifying the change history on demand, and the history
//! itself, newest first and paged.

use askama::Template;
use axum::extract::Query;
use axum::http::StatusCode;
use axum::response::Response;
use serde::Deserialize;
use serde_json::Value;

use super::{Ctx, Layout, Shop, fail, render};
use crate::ui::labels;
use crate::ui::time::{fmt_in_zone, zone};

/// History entries per page.
pub const PAGE: usize = 50;

#[derive(Deserialize)]
pub struct StorageOut {
    pub free_bytes: Option<u64>,
    pub bytes_per_day: u64,
    pub days_left: Option<f64>,
    pub low: bool,
}

#[derive(Deserialize)]
pub struct HealthOut {
    pub storage: StorageOut,
    pub audit_ok: bool,
}

#[derive(Deserialize)]
pub struct AuditEntry {
    pub seq: i64,
    pub ts_ms: i64,
    pub actor_user_id: Option<i64>,
    pub shop_id: Option<i64>,
    pub entity: String,
    pub entity_id: i64,
    pub action: String,
    pub data: Value,
}

#[derive(Deserialize)]
pub struct VerifyOut {
    pub ok: bool,
    pub entries: Option<i64>,
    pub first_bad_seq: Option<i64>,
}

pub struct HistoryRow {
    pub seq: i64,
    pub when: String,
    pub who: String,
    pub what: String,
}

#[derive(Template)]
#[template(path = "system.html")]
pub struct SystemPage {
    pub l: Layout,
    pub free: String,
    pub per_day: String,
    pub days_left: String,
    pub low: bool,
    pub audit_ok: bool,
    /// Set after `POST /system/verify`.
    pub verified: Option<VerifyOut>,
    pub rows: Vec<HistoryRow>,
    pub older: String,
    pub newest: bool,
}

#[derive(Default, Deserialize)]
pub struct HistoryQuery {
    #[serde(default)]
    before_seq: String,
}

fn bytes(n: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = n as f64;
    let mut u = 0;
    while v >= 1000.0 && u < UNITS.len() - 1 {
        v /= 1000.0;
        u += 1;
    }
    if u == 0 {
        format!("{n} B")
    } else {
        format!("{v:.1} {}", UNITS[u])
    }
}

/// Keys of a history entry never shown, whatever an entry holds.
const HIDDEN: [&str; 4] = ["password", "ciphertext", "nonce", "password_hash"];

fn value_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => "none".into(),
        other => other.to_string(),
    }
}

/// "Machine #5 added — name: Washer 60, kind: washer".
fn what(e: &AuditEntry) -> String {
    let mut s = format!(
        "{} #{} {}",
        labels::audit_entity(&e.entity),
        e.entity_id,
        labels::audit_action(&e.action)
    );
    if let Value::Object(m) = &e.data {
        let parts: Vec<String> = m
            .iter()
            .filter(|(k, _)| !HIDDEN.iter().any(|h| k.contains(h)))
            .map(|(k, v)| format!("{}: {}", k.replace('_', " "), value_text(v)))
            .collect();
        if !parts.is_empty() {
            s.push_str(" — ");
            s.push_str(&parts.join(", "));
        }
    }
    s
}

async fn show(ctx: &Ctx, before: Option<i64>, verified: Option<VerifyOut>) -> Response {
    let health: HealthOut = match ctx.api.get("/api/health").await {
        Ok(h) => h,
        Err(e) => return fail(e),
    };
    let (l, _) = match Layout::build(ctx, "System", None, "system").await {
        Ok(v) => v,
        Err(r) => return r,
    };
    let shops: Vec<Shop> = match ctx.api.get("/api/shops").await {
        Ok(s) => s,
        Err(e) => return fail(e),
    };
    let path = match before {
        Some(b) => format!("/api/audit?limit={PAGE}&before_seq={b}"),
        None => format!("/api/audit?limit={PAGE}"),
    };
    let entries: Vec<AuditEntry> = match ctx.api.get(&path).await {
        Ok(e) => e,
        Err(e) => return fail(e),
    };
    // Entries of a shop are in its zone; the rest in the first shop's (or UTC).
    let fallback = shops.first().map_or("UTC", |s| s.time_zone.as_str());
    let zone_of = |shop: Option<i64>| {
        zone(
            shop.and_then(|id| shops.iter().find(|s| s.id == id))
                .map_or(fallback, |s| s.time_zone.as_str()),
        )
    };
    let older = match entries.last() {
        Some(last) if entries.len() == PAGE && last.seq > 1 => {
            format!("/system?before_seq={}", last.seq)
        }
        _ => String::new(),
    };
    let rows = entries
        .iter()
        .map(|e| HistoryRow {
            seq: e.seq,
            when: fmt_in_zone(e.ts_ms, zone_of(e.shop_id)),
            who: match e.actor_user_id {
                None => "Server".into(),
                Some(id) if id == ctx.me.id => ctx.me.login.clone(),
                Some(id) => format!("User #{id}"),
            },
            what: what(e),
        })
        .collect();
    let s = &health.storage;
    let page = SystemPage {
        l,
        free: s.free_bytes.map_or_else(|| "Cannot be read".into(), bytes),
        per_day: if s.bytes_per_day == 0 {
            "Not measured yet".into()
        } else {
            format!("{} a day", bytes(s.bytes_per_day))
        },
        days_left: match s.days_left {
            Some(d) => format!("About {} days", d.floor().max(0.0)),
            None => "Not known yet".into(),
        },
        low: s.low,
        audit_ok: health.audit_ok,
        verified,
        rows,
        older,
        newest: before.is_some(),
    };
    render(StatusCode::OK, &page)
}

/// `GET /system`.
pub async fn page(ctx: Ctx, Query(q): Query<HistoryQuery>) -> Response {
    let before = q.before_seq.trim().parse::<i64>().ok().filter(|n| *n > 0);
    show(&ctx, before, None).await
}

/// `POST /system/verify`: walks the change history and shows the result; a broken result also
/// turns on the warning on every screen.
pub async fn verify(ctx: Ctx) -> Response {
    match ctx.api.get::<VerifyOut>("/api/audit/verify").await {
        Ok(v) => show(&ctx, None, Some(v)).await,
        Err(e) => fail(e),
    }
}
