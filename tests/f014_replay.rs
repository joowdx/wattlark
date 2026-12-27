//! Spec 014: what its steps make of an order, over the examples that the app's tests read too.

use crate::f014_examples;

use app::services::order_replay::{Entry, NoEffect, Outcome, Run, RunState, Sold, Step, replay};
use laravel::str::Uuid;

#[test]
fn f014_as2_10_each_order_is_in_the_stage_its_steps_say() {
    assert!(f014_examples::agree(include_str!("fixtures/queue_orders.json")) > 50);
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
        things: Vec::new(),
        queues: Vec::new(),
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
    assert!(replay(&sold, &[], &entries).stays[0].still_in.is_empty());
    entries.push(entry(2, 60, Step::StillIn { run }));
    let now = replay(&sold, &[], &entries);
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
        things: Vec::new(),
        queues: Vec::new(),
        ms: 0,
    };
    let machine = Uuid::from_u128(9);
    let now = replay(
        &sold,
        &[],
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
