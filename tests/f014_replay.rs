//! Spec 014: what its steps make of an order, over the examples that the app's tests read too.

use app::services::order_replay::{
    Entry, NoEffect, OrderNow, Outcome, PartNow, Run, RunNow, RunState, Sold, Step, replay,
};
use laravel::str::Uuid;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Examples {
    orders: Vec<Example>,
}

#[derive(Deserialize)]
struct Example {
    what: String,
    washes: i64,
    dries: i64,
    #[serde(default)]
    tracked: bool,
    sold_ms: i64,
    entries: Vec<ExampleEntry>,
    runs: Value,
    stage: Value,
    since_ms: i64,
    laundry: Value,
    services: Value,
    no_effect: Value,
    taken_back: Value,
    handled: bool,
}

#[derive(Deserialize)]
struct ExampleEntry {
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
    fn entry(self) -> Entry {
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
            submission: self.submission,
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

#[test]
fn f014_as2_10_each_order_is_in_the_stage_its_steps_say() {
    let text = include_str!("fixtures/queue_orders.json");
    let examples: Examples = serde_json::from_str(text).unwrap();
    assert!(examples.orders.len() > 50);
    for example in examples.orders {
        let what = example.what;
        let sold = Sold {
            washes: example.washes,
            dries: example.dries,
            tracked: example.tracked,
            ms: example.sold_ms,
        };
        let entries: Vec<_> = example
            .entries
            .into_iter()
            .map(ExampleEntry::entry)
            .collect();
        let now = replay(sold, &entries);
        assert_eq!(json!(now.stage), example.stage, "{what}: stage");
        assert_eq!(now.since_ms, example.since_ms, "{what}: since");
        let runs: Value = now.runs.iter().map(run_json).collect();
        assert_eq!(runs, example.runs, "{what}: runs");
        assert_eq!(part_json(&now.laundry), example.laundry, "{what}: laundry");
        assert_eq!(
            part_json(&now.services),
            example.services,
            "{what}: services"
        );
        assert_eq!(no_effect(&now), example.no_effect, "{what}: without effect");
        assert_eq!(taken_back(&now), example.taken_back, "{what}: taken back");
        assert_eq!(now.handled, example.handled, "{what}: handled");

        let backwards: Vec<_> = entries.into_iter().rev().collect();
        assert_eq!(replay(sold, &backwards), now, "{what}: in any order");
    }
}

fn entry(id: u128, ts_ms: i64, step: Step) -> Entry {
    Entry {
        id: Uuid::from_u128(id),
        submission: id.to_string(),
        position: 0,
        step,
        ts_ms,
        arrived_ms: ts_ms,
    }
}

#[test]
fn f014_as2_12_saying_that_it_is_still_in_watches_the_machine_from_then_on() {
    let run = Run {
        kind: app::models::MachineKind::Washer,
        no: 1,
    };
    let sold = Sold {
        washes: 1,
        dries: 0,
        tracked: false,
        ms: 0,
    };
    let machine = Uuid::from_u128(9);
    let mut entries = vec![entry(
        1,
        10,
        Step::PutIn {
            run,
            machine,
            running: None,
            others: None,
        },
    )];
    assert!(replay(sold, &entries).stays[0].still_in.is_empty());
    entries.push(entry(2, 60, Step::StillIn { run }));
    let now = replay(sold, &entries);
    assert_eq!(now.stays[0].still_in, [60]);
    assert_eq!(now.runs[0].put_in.unwrap().ms, 10);
}

#[test]
fn f014_as2_3_a_run_that_was_not_sold_is_no_run_of_the_order() {
    let run = Run {
        kind: app::models::MachineKind::Dryer,
        no: 2,
    };
    let sold = Sold {
        washes: 1,
        dries: 1,
        tracked: false,
        ms: 0,
    };
    let machine = Uuid::from_u128(9);
    let now = replay(
        sold,
        &[entry(
            1,
            10,
            Step::PutIn {
                run,
                machine,
                running: None,
                others: None,
            },
        )],
    );
    let why = Outcome::NoEffect(NoEffect::NoSuchRun);
    assert_eq!(now.outcome(Uuid::from_u128(1)), Some(why));
    assert!(now.runs.iter().all(|r| r.state == RunState::Waiting));
}
