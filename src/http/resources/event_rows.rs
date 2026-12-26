//! One line of the events page (005 AS4-1): the event and where it happened, in words.

use laravel::str::Uuid;
use std::collections::HashMap;

use serde::Serialize;

use super::labels;
use crate::models::{Event, EventKind, Fitting, GapCause, Machine, Meter, MeterChannel};
use crate::services::Drivers;

/// The names of a shop's machines and meters, and which machine each channel measured when.
pub struct EventPlaces {
    machines: HashMap<Uuid, String>,
    meters: HashMap<Uuid, String>,
    channels: HashMap<Uuid, Vec<MeterChannel>>,
    fitted: Vec<Fitting>,
}

impl EventPlaces {
    pub async fn load(
        shop: Uuid,
        machines: &[Machine],
        meters: &[Meter],
        drivers: &Drivers,
    ) -> laravel::Result<Self> {
        let called = |m: &Meter| format!("{} {}", drivers.called(&m.driver, &m.model), m.mac);
        Ok(Self {
            machines: machines.iter().map(|m| (m.id, m.name.clone())).collect(),
            meters: meters.iter().map(|m| (m.id, called(m))).collect(),
            channels: MeterChannel::by_meter(shop).await?,
            fitted: Fitting::all_in_shop(shop).await?,
        })
    }

    /// Its machine; else the machines the whole meter measured then; else the meter, or one of
    /// its channels; else the whole shop.
    fn of(&self, event: &Event) -> String {
        if let Some(name) = event.machine_id.and_then(|id| self.machines.get(&id)) {
            return name.clone();
        }
        let Some((meter, name)) = event
            .meter_id
            .and_then(|id| Some((id, self.meters.get(&id)?)))
        else {
            return "Whole shop".to_owned();
        };
        let channels = self.channels.get(&meter).map_or(&[][..], Vec::as_slice);
        if let Some(own) = event.channel_id {
            let number = channels.iter().find(|c| c.id == own).map(|c| c.number);
            return match number.filter(|_| channels.len() > 1) {
                Some(number) => format!("{name} · Channel {number}"),
                None => name.clone(),
            };
        }
        let at = event.started_ms;
        let then = |f: &&Fitting| f.from_ms <= at && f.to_ms.is_none_or(|to| to > at);
        let names: Vec<&str> = channels
            .iter()
            .filter_map(|c| {
                self.fitted
                    .iter()
                    .filter(then)
                    .find(|f| f.channel_id == c.id)
            })
            .filter_map(|f| Some(self.machines.get(&f.machine_id)?.as_str()))
            .collect();
        match names.is_empty() {
            true => name.clone(),
            false => names.join(", "),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct EventRow {
    pub id: Uuid,
    pub kind: EventKind,
    /// The kind in words, by the cause's side (009 US5).
    pub word: &'static str,
    pub cause: Option<GapCause>,
    pub machine_id: Option<Uuid>,
    pub meter_id: Option<Uuid>,
    pub place: String,
    pub started_ms: i64,
    pub ended_ms: Option<i64>,
    pub detail: String,
}

impl EventRow {
    pub fn list(events: Vec<Event>, places: &EventPlaces) -> Vec<Self> {
        events
            .into_iter()
            .map(|e| {
                let place = places.of(&e);
                Self {
                    id: e.id,
                    kind: e.kind,
                    word: labels::event(e.kind, e.cause),
                    cause: e.cause,
                    machine_id: e.machine_id,
                    meter_id: e.meter_id,
                    place,
                    started_ms: e.started_ms,
                    ended_ms: e.ended_ms,
                    detail: e.detail,
                }
            })
            .collect()
    }
}
