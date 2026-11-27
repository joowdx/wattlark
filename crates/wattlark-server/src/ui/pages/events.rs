//! The events list (005 US4): newest first, filtered by machine, kind, cause and dates in the
//! shop's zone, paged with an "Older" link (data-model.md `EventRow`, `EventFilter`).

use std::collections::{BTreeMap, HashMap};

use askama::Template;
use axum::extract::{Path, Query};
use axum::http::StatusCode;
use axum::response::Response;
use chrono::NaiveDate;
use serde::Deserialize;
use wattlark_core::witness::{EventKind, GapCause};

use super::{Ctx, Device, Layout, Machine, Opt, fail, render};
use crate::ui::labels;
use crate::ui::time::{duration_text, fmt_in_zone, local_date_range_ms, zone};

/// Events per page; the "Older" link shows when a page is full.
pub const PAGE: usize = 100;

#[derive(Deserialize)]
pub struct Event {
    pub id: i64,
    pub device_id: Option<i64>,
    pub machine_id: Option<i64>,
    pub kind: String,
    pub cause: Option<String>,
    pub started_ms: i64,
    pub ended_ms: Option<i64>,
    pub detail: String,
}

/// data-model.md `EventRow`.
pub struct EventRow {
    pub id: i64,
    pub kind: String,
    pub cause: String,
    pub machine: String,
    pub start: String,
    pub end: String,
    pub duration: String,
    pub detail: String,
    pub ongoing: bool,
}

/// data-model.md `EventFilter`, as typed in the address.
#[derive(Default, Deserialize)]
pub struct EventFilter {
    #[serde(default)]
    pub machine_id: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub cause: String,
    #[serde(default)]
    pub from: String,
    #[serde(default)]
    pub to: String,
    #[serde(default)]
    pub before_id: String,
}

#[derive(Template)]
#[template(path = "events.html")]
pub struct EventsPage {
    pub l: Layout,
    pub f: EventFilter,
    pub fields: BTreeMap<String, String>,
    pub rows: Vec<EventRow>,
    pub machines: Vec<Opt>,
    pub kinds: Vec<Opt>,
    pub causes: Vec<Opt>,
    /// The "Older" link, or empty on the last page.
    pub older: String,
    /// Set when the page is a later one, to go back to the newest events.
    pub newest: String,
    pub zone_name: String,
}

impl EventsPage {
    pub fn err(&self, name: &str) -> &str {
        self.fields.get(name).map_or("", String::as_str)
    }
}

fn date(v: &str) -> Result<Option<NaiveDate>, ()> {
    let v = v.trim();
    if v.is_empty() {
        return Ok(None);
    }
    NaiveDate::parse_from_str(v, "%Y-%m-%d")
        .map(Some)
        .map_err(|_| ())
}

fn id(v: &str) -> Option<i64> {
    v.trim().parse().ok().filter(|n: &i64| *n > 0)
}

/// Percent-encodes everything but unreserved characters.
fn encode(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    for b in v.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// `?a=b&c=d` from the non-empty pairs, URL-encoded.
fn query(pairs: &[(&str, &str)]) -> String {
    let q: Vec<String> = pairs
        .iter()
        .filter(|(_, v)| !v.is_empty())
        .map(|(k, v)| format!("{k}={}", encode(v)))
        .collect();
    if q.is_empty() {
        String::new()
    } else {
        format!("?{}", q.join("&"))
    }
}

/// `GET /shops/{id}/events`.
pub async fn page(ctx: Ctx, Path(shop): Path<i64>, Query(f): Query<EventFilter>) -> Response {
    let (l, current) = match Layout::build(&ctx, "Events", Some(shop), "events").await {
        Ok(v) => v,
        Err(r) => return r,
    };
    let zone_name = current.map(|s| s.time_zone).unwrap_or_default();
    let tz = zone(&zone_name);

    let mut fields = BTreeMap::new();
    let from = date(&f.from).unwrap_or_else(|()| {
        fields.insert("from".into(), "Enter a date as YYYY-MM-DD.".into());
        None
    });
    let to = date(&f.to).unwrap_or_else(|()| {
        fields.insert("to".into(), "Enter a date as YYYY-MM-DD.".into());
        None
    });
    if let (Some(a), Some(b)) = (from, to)
        && b < a
    {
        fields.insert(
            "to".into(),
            "The end date must be on or after the start date.".into(),
        );
    }
    let kind = EventKind::parse(&f.kind);
    let cause = GapCause::parse(&f.cause);
    let machine = id(&f.machine_id);

    let machine_list: Vec<Machine> = match ctx.api.get(&format!("/api/shops/{shop}/machines")).await
    {
        Ok(m) => m,
        Err(e) => return fail(e),
    };
    let devices: Vec<Device> = match ctx.api.get(&format!("/api/shops/{shop}/devices")).await {
        Ok(d) => d,
        Err(e) => return fail(e),
    };

    let mut rows = Vec::new();
    let mut older = String::new();
    if fields.is_empty() {
        let (from_ms, to_ms) = local_date_range_ms(from, to, tz);
        let mut q: HashMap<&str, String> = HashMap::new();
        q.insert("shop_id", shop.to_string());
        q.insert("limit", PAGE.to_string());
        if let Some(m) = machine {
            q.insert("machine_id", m.to_string());
        }
        if let Some(k) = kind {
            q.insert("kind", k.as_str().into());
        }
        if let Some(c) = cause {
            q.insert("cause", c.as_str().into());
        }
        if let Some(t) = from_ms {
            q.insert("from_ms", t.to_string());
        }
        if let Some(t) = to_ms {
            q.insert("to_ms", t.to_string());
        }
        if let Some(b) = id(&f.before_id) {
            q.insert("before_id", b.to_string());
        }
        let mut pairs: Vec<(&str, &str)> = q.iter().map(|(k, v)| (*k, v.as_str())).collect();
        pairs.sort_unstable();
        let events: Vec<Event> = match ctx.api.get(&format!("/api/events{}", query(&pairs))).await {
            Ok(e) => e,
            Err(e) => return fail(e),
        };
        let now = ctx.ui.app.clock.wall_ms();
        if events.len() == PAGE
            && let Some(last) = events.last()
        {
            older = format!(
                "/shops/{shop}/events{}",
                query(&[
                    ("machine_id", f.machine_id.trim()),
                    ("kind", f.kind.trim()),
                    ("cause", f.cause.trim()),
                    ("from", f.from.trim()),
                    ("to", f.to.trim()),
                    ("before_id", &last.id.to_string()),
                ])
            );
        }
        rows = events
            .into_iter()
            .map(|e| {
                let place = e
                    .machine_id
                    .and_then(|m| machine_list.iter().find(|x| x.id == m))
                    .map(|m| m.name.clone())
                    .or_else(|| {
                        e.device_id
                            .and_then(|d| devices.iter().find(|x| x.id == d))
                            .map(|d| format!("Plug {}", d.mac))
                    })
                    .unwrap_or_else(|| "Whole shop".into());
                let (end, duration) = match e.ended_ms {
                    None => ("ongoing".to_string(), duration_text(now - e.started_ms)),
                    Some(t) if t == e.started_ms => ("—".to_string(), "—".to_string()),
                    Some(t) => (fmt_in_zone(t, tz), duration_text(t - e.started_ms)),
                };
                EventRow {
                    id: e.id,
                    kind: labels::kind_code(&e.kind),
                    cause: e
                        .cause
                        .as_deref()
                        .map(labels::cause_code)
                        .unwrap_or_default(),
                    machine: place,
                    start: fmt_in_zone(e.started_ms, tz),
                    ongoing: e.ended_ms.is_none(),
                    end,
                    duration,
                    detail: e.detail,
                }
            })
            .collect();
    }

    let newest = if id(&f.before_id).is_some() {
        format!(
            "/shops/{shop}/events{}",
            query(&[
                ("machine_id", f.machine_id.trim()),
                ("kind", f.kind.trim()),
                ("cause", f.cause.trim()),
                ("from", f.from.trim()),
                ("to", f.to.trim()),
            ])
        )
    } else {
        String::new()
    };
    let current_machine = machine.map(|m| m.to_string()).unwrap_or_default();
    let machines = std::iter::once(Opt::new("", "Any machine", &current_machine))
        .chain(
            machine_list
                .iter()
                .map(|m| Opt::new(m.id.to_string(), m.name.clone(), &current_machine)),
        )
        .collect();
    let current_kind = kind.map_or("", EventKind::as_str);
    let kinds = std::iter::once(Opt::new("", "Any kind", current_kind))
        .chain(
            EventKind::ALL
                .iter()
                .map(|k| Opt::new(k.as_str(), labels::kind(*k), current_kind)),
        )
        .collect();
    let current_cause = cause.map_or("", GapCause::as_str);
    let causes = std::iter::once(Opt::new("", "Any cause", current_cause))
        .chain(
            GapCause::ALL
                .iter()
                .map(|c| Opt::new(c.as_str(), labels::cause(*c), current_cause)),
        )
        .collect();
    let status = if fields.is_empty() {
        StatusCode::OK
    } else {
        StatusCode::BAD_REQUEST
    };
    render(
        status,
        &EventsPage {
            l,
            f,
            fields,
            rows,
            machines,
            kinds,
            causes,
            older,
            newest,
            zone_name,
        },
    )
}
