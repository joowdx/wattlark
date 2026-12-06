//! One line of the events page (005 AS4-1): the event and where it happened, in words.

use laravel::str::Uuid;
use std::collections::HashMap;

use serde::Serialize;

use super::labels;
use crate::models::{Event, EventKind, GapCause, Machine, Plug};

#[derive(Debug, Serialize)]
pub struct EventRow {
    pub id: Uuid,
    pub kind: EventKind,
    /// The kind in words, by the cause's side (009 US5).
    pub word: &'static str,
    pub cause: Option<GapCause>,
    pub machine_id: Option<Uuid>,
    pub device_id: Option<Uuid>,
    pub place: String,
    pub started_ms: i64,
    pub ended_ms: Option<i64>,
    pub detail: String,
}

impl EventRow {
    /// The events, each placed at its machine, else its plug, else the whole shop.
    pub fn list(events: Vec<Event>, machines: &[Machine], plugs: &[Plug]) -> Vec<Self> {
        let names: HashMap<Uuid, &str> = machines.iter().map(|m| (m.id, m.name.as_str())).collect();
        let macs: HashMap<Uuid, &str> = plugs.iter().map(|p| (p.id, p.mac.as_str())).collect();
        events
            .into_iter()
            .map(|e| {
                let machine = e.machine_id.and_then(|id| names.get(&id));
                let plug = e.device_id.and_then(|id| macs.get(&id));
                let place = match (machine, plug) {
                    (Some(name), _) => (*name).to_owned(),
                    (None, Some(mac)) => format!("Plug {mac}"),
                    (None, None) => "Whole shop".to_owned(),
                };
                Self {
                    id: e.id,
                    kind: e.kind,
                    word: labels::event(e.kind, e.cause),
                    cause: e.cause,
                    machine_id: e.machine_id,
                    device_id: e.device_id,
                    place,
                    started_ms: e.started_ms,
                    ended_ms: e.ended_ms,
                    detail: e.detail,
                }
            })
            .collect()
    }
}
