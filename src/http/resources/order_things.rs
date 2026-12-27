//! What of an order is where (028 contracts/owner-web.md "What the pages are given"): its single items
//! in each queue, its loads, and what is out.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{MachineKind, Phone, SoldItem, User};
use crate::services::order_replay::{At, PartNow, Thing};
use crate::services::order_states::OrderState;

/// A wash or a dry, or a single item by its place in the sale.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum ThingResource {
    Run {
        run: MachineKind,
        no: i64,
    },
    Item {
        line: i64,
        #[serde(skip_serializing_if = "Option::is_none")]
        part: Option<i64>,
        piece: i64,
    },
}

#[derive(Debug, Serialize)]
pub struct LaundryNow {
    #[serde(flatten)]
    pub part: PartNow,
    pub loads: Vec<LoadNow>,
}

/// A wash with its dry.
#[derive(Debug, Serialize)]
pub struct LoadNow {
    pub no: i64,
    pub things: Vec<ThingResource>,
    /// The release that took the last of it.
    pub released: Option<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct QueuePartRow {
    pub queue_id: Uuid,
    /// The id of the lowest step of those in the shop, `ready` or `released`.
    pub step: String,
    pub since_ms: i64,
    pub things: Vec<ThingRow>,
}

#[derive(Debug, Serialize)]
pub struct ThingRow {
    pub thing: ThingResource,
    /// The id of its step, or `ready`; where it was once it is out.
    pub step: String,
    pub since_ms: i64,
    pub by: Option<String>,
    /// As it was when marked.
    pub step_name: String,
    pub undoes_next: Option<Uuid>,
    pub released: Option<Uuid>,
}

/// A release that stands.
#[derive(Debug, Serialize)]
pub struct ReleaseRow {
    pub id: Uuid,
    pub ms: i64,
    pub by: String,
    /// The tablet it came from; none when released on the web.
    pub device: Option<String>,
    /// Something of it was not ready yet.
    pub early: bool,
    pub reason: Option<String>,
    pub things: Vec<ThingResource>,
}

/// The names of those who marked something, and of the tablets they did it on.
pub(super) struct Markers {
    people: HashMap<Uuid, String>,
    phones: HashMap<Uuid, String>,
}

impl Markers {
    pub(super) async fn of(orders: &[OrderState]) -> laravel::Result<Self> {
        let entries = orders.iter().flat_map(|o| &o.entries);
        Ok(Self {
            people: User::names(entries.clone().map(|e| e.user_id)).await?,
            phones: Phone::names(entries.filter_map(|e| e.phone_id)).await?,
        })
    }

    pub(super) fn person(&self, id: Uuid) -> String {
        self.people.get(&id).cloned().unwrap_or_default()
    }

    pub(super) fn phone(&self, id: Uuid) -> Option<String> {
        self.phones.get(&id).cloned()
    }
}

impl ThingResource {
    /// None for something of a sale that was voided since.
    pub(super) fn new(thing: &Thing, bought: &[SoldItem]) -> Option<Self> {
        let piece = match thing {
            Thing::Run(run) => {
                return Some(Self::Run {
                    run: run.kind,
                    no: run.no,
                });
            }
            Thing::Piece(piece) => piece,
        };
        let sold = (piece.line, piece.part);
        let item = bought.iter().find(|i| (i.line_id, i.part_id) == sold)?;
        Some(Self::Item {
            line: item.line_no,
            part: item.part_no,
            piece: piece.no,
        })
    }

    pub(super) fn many(things: &[Thing], bought: &[SoldItem]) -> Vec<Self> {
        let things = things.iter();
        things.filter_map(|t| Self::new(t, bought)).collect()
    }
}

impl LaundryNow {
    pub(super) fn of(state: &OrderState) -> Option<Self> {
        let part = state.now.laundry.clone()?;
        let loads = state.now.loads().into_iter().map(|load| LoadNow {
            no: load.no,
            released: load.released,
            things: load
                .runs
                .iter()
                .map(|run| ThingResource::Run {
                    run: run.kind,
                    no: run.no,
                })
                .collect(),
        });
        Some(Self {
            part,
            loads: loads.collect(),
        })
    }
}

impl QueuePartRow {
    pub(super) fn list(state: &OrderState, markers: &Markers) -> Vec<Self> {
        let by = |id: Uuid| Some(markers.person(state.entry(id)?.user_id));
        let parts = state.now.queues.iter().map(|part| Self {
            queue_id: part.queue,
            step: part.at.map_or_else(|| "released".to_owned(), step),
            since_ms: part.since_ms,
            things: part
                .things
                .iter()
                .filter_map(|now| {
                    Some(ThingRow {
                        thing: ThingResource::new(&Thing::Piece(now.piece), &state.bought)?,
                        step: step(now.at),
                        since_ms: now.since_ms,
                        by: now.by.and_then(by),
                        step_name: now.name.clone(),
                        undoes_next: now.undoes_next,
                        released: now.released,
                    })
                })
                .collect(),
        });
        parts.collect()
    }
}

fn step(at: At) -> String {
    match at {
        At::Step(id) => id.to_string(),
        At::Ready => "ready".to_owned(),
    }
}

impl ReleaseRow {
    /// The first one made first.
    pub(super) fn list(state: &OrderState, markers: &Markers) -> Vec<Self> {
        let releases = state.now.releases.iter().filter_map(|release| {
            let entry = state.entry(release.entry)?;
            Some(Self {
                id: entry.id,
                ms: entry.ts_ms,
                by: markers.person(entry.user_id),
                device: entry.phone_id.and_then(|id| markers.phone(id)),
                early: release.early,
                reason: entry.reason.clone(),
                things: ThingResource::many(&release.things, &state.bought),
            })
        });
        releases.collect()
    }
}
