//! The examples of what its steps make of an order, which the app's tests read too.
#![allow(dead_code)]

use app::services::order_replay::{
    Addition, At, Entry, Load, Mark, OrderNow, Outcome, OwnStep, PartNow, Piece, QueuePart,
    QueueSteps, ReleaseNow, Run, RunNow, Sold, Step, Thing, ThingNow, replay,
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
    pub shop_queues: Value,
    pub things: Value,
    pub sold_ms: i64,
    pub entries: Value,
    pub at: Vec<PhotosAt>,
}

/// Whether the photos of the laundry could change at a time, and the single items whose could.
#[derive(Deserialize)]
pub struct PhotosAt {
    pub ms: i64,
    pub laundry: bool,
    pub open: Value,
}

#[derive(Deserialize)]
pub struct Example {
    pub what: String,
    pub washes: i64,
    pub dries: i64,
    /// Those of the shop, as the contract has them.
    pub shop_queues: Value,
    /// Each single item with a queue, and the queues it was sold in.
    pub things: Value,
    pub sold_ms: i64,
    /// What was added to it later (024).
    #[serde(default)]
    pub additions: Value,
    pub entries: Vec<ExampleEntry>,
    pub runs: Value,
    pub stage: Value,
    pub since_ms: i64,
    pub laundry: Value,
    /// How far it is in each queue.
    pub queues: Value,
    pub releases: Value,
    pub no_effect: Value,
    pub taken_back: Value,
    pub handled: bool,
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
    queue_id: Option<u128>,
    from_step_id: Option<u128>,
    to_step_id: Option<u128>,
    step_name: Option<String>,
    /// None from before 028.
    things: Option<Value>,
    ts_ms: i64,
    arrived_ms: i64,
}

fn id(value: &Value) -> Option<Uuid> {
    value.as_u64().map(|id| Uuid::from_u128(id.into()))
}

fn number(id: Uuid) -> u64 {
    id.as_u128() as u64
}

fn list<T>(values: &Value, read: impl Fn(&Value) -> T) -> Vec<T> {
    values.as_array().into_iter().flatten().map(read).collect()
}

fn thing(value: &Value) -> Thing {
    match value["run"].as_str() {
        Some(_) => Thing::Run(Run {
            kind: serde_json::from_value(value["run"].clone()).unwrap(),
            no: value["no"].as_i64().unwrap(),
        }),
        None => Thing::Piece(piece(value)),
    }
}

fn piece(value: &Value) -> Piece {
    Piece {
        line: id(&value["line"]).unwrap(),
        part: id(&value["part"]),
        no: value["piece"].as_i64().unwrap(),
    }
}

fn thing_json(thing: &Thing) -> Value {
    match thing {
        Thing::Run(run) => json!({ "run": run.kind, "no": run.no }),
        Thing::Piece(piece) => {
            let mut json = json!({ "line": number(piece.line) });
            if let Some(part) = piece.part {
                json["part"] = json!(number(part));
            }
            json["piece"] = json!(piece.no);
            json
        }
    }
}

fn queue(value: &Value) -> QueueSteps {
    QueueSteps {
        id: id(&value["id"]).unwrap(),
        original: value["original"].as_bool().unwrap(),
        steps: list(&value["steps"], |step| OwnStep {
            id: id(&step["id"]).unwrap(),
            name: step["name"].as_str().unwrap().to_owned(),
            place: step["place"].as_i64().unwrap(),
            removed_ms: step["removed_ms"].as_i64(),
            before: id(&step["before_id"]),
        }),
    }
}

/// What was sold, in the queues of an example.
pub fn sold(washes: i64, dries: i64, things: &Value, queues: &Value, ms: i64) -> Sold {
    let of = |value: &Value| {
        let queues = list(&value["queues"], |queue| id(queue).unwrap());
        (piece(&value["thing"]), queues)
    };
    Sold {
        washes,
        dries,
        things: list(things, of),
        queues: list(queues, queue),
        ms,
    }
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
        let of = |id: Option<u128>| id.map(Uuid::from_u128);
        let mark = || Mark {
            queue: of(self.queue_id),
            from: of(self.from_step_id),
            to: of(self.to_step_id),
            name: self.step_name.clone(),
            things: self.things.as_ref().map(|things| list(things, piece)),
        };
        let things = || self.things.as_ref().map(|things| list(things, thing));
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
            "started" => Step::Started(mark()),
            "finished" => Step::Finished(mark()),
            "released" => Step::Released {
                reason: self.reason.clone(),
                things: things(),
            },
            "named" => Step::Named,
            "undo" => Step::Undo {
                undoes: Uuid::from_u128(self.undoes.unwrap()),
                things: things(),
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

fn load_json(load: &Load) -> Value {
    let runs = load.runs.iter().map(|run| thing_json(&Thing::Run(*run)));
    json!({
        "no": load.no,
        "things": runs.collect::<Value>(),
        "released": load.released.map(number),
    })
}

fn laundry_json(part: &PartNow, now: &OrderNow) -> Value {
    json!({
        "stage": part.stage,
        "since_ms": part.since_ms,
        "undoes_next": part.undoes_next.map(number),
        "loads": now.loads().iter().map(load_json).collect::<Value>(),
    })
}

fn at_json(at: At) -> Value {
    match at {
        At::Step(id) => json!(number(id)),
        At::Ready => json!("ready"),
    }
}

fn thing_now_json(thing: &ThingNow) -> Value {
    json!({
        "thing": thing_json(&Thing::Piece(thing.piece)),
        "step": at_json(thing.at),
        "since_ms": thing.since_ms,
        "by": thing.by.map(number),
        "step_name": thing.name,
        "undoes_next": thing.undoes_next.map(number),
        "released": thing.released.map(number),
    })
}

fn queue_json(part: &QueuePart) -> Value {
    json!({
        "queue_id": number(part.queue),
        "step": part.at.map_or(json!("released"), at_json),
        "since_ms": part.since_ms,
        "things": part.things.iter().map(thing_now_json).collect::<Value>(),
    })
}

fn release_json(release: &ReleaseNow) -> Value {
    json!({
        "id": number(release.entry),
        "ms": release.ms,
        "early": release.early,
        "things": release.things.iter().map(thing_json).collect::<Value>(),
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
        let (things, queues) = (&self.things, &self.shop_queues);
        sold(self.washes, self.dries, things, queues, self.sold_ms)
    }

    pub fn additions(&self) -> Vec<Addition> {
        list(&self.additions, |added| Addition {
            ms: added["ts_ms"].as_i64().unwrap(),
            to: thing(&added["to"]),
            run: added.get("run").map(|run| match thing(run) {
                Thing::Run(run) => run,
                Thing::Piece(_) => panic!("no run {run}"),
            }),
            queues: list(&added["queues"], |queue| id(queue).unwrap()),
            runs: list(&added["runs"], |run| match thing(run) {
                Thing::Run(run) => run,
                Thing::Piece(_) => panic!("no run {run}"),
            }),
        })
    }

    pub fn entries(&self) -> Vec<Entry> {
        self.entries.iter().map(ExampleEntry::entry).collect()
    }
}

/// The single items that `values` names.
pub fn pieces(values: &Value) -> Vec<Piece> {
    list(values, piece)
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
        "laundry": now.laundry.as_ref().map(|part| laundry_json(part, now)),
        "queues": now.queues.iter().map(queue_json).collect::<Value>(),
        "releases": now.releases.iter().map(release_json).collect::<Value>(),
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
        let now = replay(&example.sold(), &added, &entries);
        let says = json!({
            "stage": example.stage,
            "since_ms": example.since_ms,
            "runs": example.runs,
            "laundry": example.laundry,
            "queues": example.queues,
            "releases": example.releases,
            "no_effect": example.no_effect,
            "taken_back": example.taken_back,
            "handled": example.handled,
        });
        assert_eq!(made(&now), says, "{what}");
        entries.reverse();
        added.reverse();
        assert_eq!(
            replay(&example.sold(), &added, &entries),
            now,
            "{what}: in any order"
        );
    }
    examples.orders.len()
}
