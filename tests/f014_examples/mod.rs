//! The examples of what its steps make of an order, which the app's tests read too.
#![allow(dead_code)]

use app::services::order_replay::{
    Addition, Entry, OrderNow, Outcome, PartNow, Run, RunNow, Sold, Step, replay,
};
use laravel::str::Uuid;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
pub struct Examples {
    pub orders: Vec<Example>,
    /// When their photos can change (021 AS4-15).
    #[serde(default)]
    pub photos: Vec<PhotoExample>,
}

#[derive(Deserialize)]
pub struct PhotoExample {
    pub what: String,
    pub washes: i64,
    pub dries: i64,
    pub tracked: bool,
    pub sold_ms: i64,
    pub entries: Value,
    pub at: Vec<PhotosAt>,
}

/// Whether the photos of each part could change at a time.
#[derive(Deserialize)]
pub struct PhotosAt {
    pub ms: i64,
    pub laundry: bool,
    pub services: bool,
}

#[derive(Deserialize)]
pub struct Example {
    pub what: String,
    pub washes: i64,
    pub dries: i64,
    #[serde(default)]
    pub tracked: bool,
    pub sold_ms: i64,
    /// What was added to it later (024).
    #[serde(default)]
    pub additions: Vec<ExampleAddition>,
    pub entries: Vec<ExampleEntry>,
    pub runs: Value,
    pub stage: Value,
    pub since_ms: i64,
    pub laundry: Value,
    pub services: Value,
    pub no_effect: Value,
    pub taken_back: Value,
    pub handled: bool,
}

#[derive(Deserialize)]
pub struct ExampleAddition {
    ts_ms: i64,
    tracked: bool,
}

#[derive(Deserialize)]
pub struct ExampleEntry {
    id: u128,
    submission: String,
    position: i64,
    step: String,
    run: Option<Value>,
    machine: Option<u128>,
    reason: Option<String>,
    undoes: Option<u128>,
    ts_ms: i64,
    arrived_ms: i64,
}

impl ExampleEntry {
    fn entry(&self) -> Entry {
        let run = || {
            let run = self.run.as_ref().unwrap();
            Run {
                kind: serde_json::from_value(run["kind"].clone()).unwrap(),
                no: run["no"].as_i64().unwrap(),
            }
        };
        let machine = || Uuid::from_u128(self.machine.unwrap());
        let step = match self.step.as_str() {
            "put_in" => Step::PutIn {
                run: run(),
                machine: machine(),
                running: None,
                others: None,
            },
            "move" => Step::Move {
                run: run(),
                machine: machine(),
                running: None,
                others: None,
            },
            "take_out" => Step::TakeOut { run: run() },
            "still_in" => Step::StillIn { run: run() },
            "not_done" => Step::NotDone {
                run: run(),
                reason: self.reason.clone().unwrap(),
            },
            "packed" => Step::Packed,
            "started" => Step::Started,
            "finished" => Step::Finished,
            "released" => Step::Released {
                reason: self.reason.clone(),
            },
            "named" => Step::Named,
            "undo" => Step::Undo {
                undoes: Uuid::from_u128(self.undoes.unwrap()),
            },
            other => panic!("no step {other}"),
        };
        Entry {
            id: Uuid::from_u128(self.id),
            submission: self.submission.clone(),
            position: self.position,
            step,
            ts_ms: self.ts_ms,
            arrived_ms: self.arrived_ms,
        }
    }
}

fn run_json(now: &RunNow) -> Value {
    let mut run = json!({ "kind": now.run.kind, "no": now.run.no, "state": now.state });
    if let Some(machine) = now.machine {
        run["machine"] = json!(machine.as_u128() as u64);
    }
    if let Some(put_in) = now.put_in {
        run["put_in_ms"] = json!(put_in.ms);
    }
    if let Some(reason) = &now.reason {
        run["reason"] = json!(reason);
    }
    run
}

fn part_json(part: &Option<PartNow>) -> Value {
    part.as_ref().map_or(Value::Null, |part| {
        json!({
            "stage": part.stage,
            "since_ms": part.since_ms,
            "undoes_next": part.undoes_next.map(|id| id.as_u128() as u64),
        })
    })
}

fn no_effect(now: &OrderNow) -> Value {
    let found = now
        .outcomes
        .iter()
        .filter_map(|(id, outcome)| match outcome {
            Outcome::NoEffect(why) => Some(json!({ "id": id.as_u128() as u64, "why": why })),
            _ => None,
        });
    found.collect()
}

fn taken_back(now: &OrderNow) -> Value {
    let found = now
        .outcomes
        .iter()
        .filter(|(_, o)| *o == Outcome::TakenBack);
    found.map(|(id, _)| json!(id.as_u128() as u64)).collect()
}

impl Example {
    pub fn sold(&self) -> Sold {
        Sold {
            washes: self.washes,
            dries: self.dries,
            tracked: self.tracked,
            ms: self.sold_ms,
        }
    }

    pub fn additions(&self) -> Vec<Addition> {
        let addition = |a: &ExampleAddition| Addition {
            ms: a.ts_ms,
            tracked: a.tracked,
        };
        self.additions.iter().map(addition).collect()
    }

    pub fn entries(&self) -> Vec<Entry> {
        self.entries.iter().map(ExampleEntry::entry).collect()
    }
}

/// The steps of an example, as the file has them.
pub fn steps(entries: &Value) -> Vec<Entry> {
    let entries: Vec<ExampleEntry> = serde_json::from_value(entries.clone()).unwrap();
    entries.iter().map(ExampleEntry::entry).collect()
}

/// What an example says that its steps make of the order.
pub fn made(now: &OrderNow) -> Value {
    json!({
        "stage": now.stage,
        "since_ms": now.since_ms,
        "runs": now.runs.iter().map(run_json).collect::<Value>(),
        "laundry": part_json(&now.laundry),
        "services": part_json(&now.services),
        "no_effect": no_effect(now),
        "taken_back": taken_back(now),
        "handled": now.handled,
    })
}

/// Its steps make of each order what `text` says, in whatever order they are read.
pub fn agree(text: &str) -> usize {
    let examples: Examples = serde_json::from_str(text).unwrap();
    for example in &examples.orders {
        let (what, mut entries) = (&example.what, example.entries());
        let mut added = example.additions();
        let now = replay(example.sold(), &added, &entries);
        let says = json!({
            "stage": example.stage,
            "since_ms": example.since_ms,
            "runs": example.runs,
            "laundry": example.laundry,
            "services": example.services,
            "no_effect": example.no_effect,
            "taken_back": example.taken_back,
            "handled": example.handled,
        });
        assert_eq!(made(&now), says, "{what}");
        entries.reverse();
        added.reverse();
        assert_eq!(
            replay(example.sold(), &added, &entries),
            now,
            "{what}: in any order"
        );
    }
    examples.orders.len()
}
