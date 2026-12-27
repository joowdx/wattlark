//! 028 over generated orders: marks, releases and undoing in the owner's queues, and changes of their
//! steps. The app's tests read what the server makes of them.

use crate::f014_examples;
use crate::f028_orders;

use std::collections::{BTreeMap, BTreeSet};

use app::services::order_replay::{
    At, Entry, Mark, OrderNow, OwnStep, Piece, QueuePart, Sold, Stage, Step, Thing, ThingNow,
    replay,
};
use f014_examples::{made, sold, steps};
use f028_orders::f014::f010::PHONE_TOKEN;
use f028_orders::f014::f013::{SECOND_TOKEN, outcomes_from, second_tablet, sign_in_on};
use f028_orders::f014::*;
use f028_orders::*;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use serde_json::{Value, json};

const FILE: &str = "tests/fixtures/queue_generated.json";

fn one_of<T: Clone>(rng: &mut StdRng, some: &[T]) -> T {
    some[rng.random_range(0..some.len())].clone()
}

/// The original queue; Shoes, whose step 204 was removed at 60; and Ironing with one step.
fn shop_queues() -> Value {
    let step = |id: i64, name: &str, place: i64| {
        let gone = id == 204;
        json!({
            "id": id, "name": name, "place": place, "created_ms": 0,
            "removed_ms": gone.then_some(60), "before_id": gone.then_some(202),
        })
    };
    let queue = |id: i64, name: &str, steps: Vec<Value>| {
        json!({
            "id": id, "name": name, "place": id / 100, "original": id == 100,
            "has_services": true, "removed_ms": null, "steps": steps,
        })
    };
    let shoes = vec![
        step(201, "To do", 0),
        step(202, "Cleaning", 1),
        step(204, "Gluing", 2),
        step(203, "Drying", 3),
    ];
    json!([
        queue(
            100,
            "Services",
            vec![step(101, "To do", 0), step(100, "In progress", 1)]
        ),
        queue(200, "Shoes", shoes),
        queue(300, "Ironing", vec![step(301, "To iron", 0)]),
    ])
}

struct Generated {
    washes: i64,
    dries: i64,
    things: Value,
    entries: Vec<Value>,
}

impl Generated {
    fn sold(&self) -> Sold {
        sold(self.washes, self.dries, &self.things, &shop_queues(), 0)
    }

    fn now(&self) -> OrderNow {
        replay(&self.sold(), &[], &self.steps())
    }

    fn steps(&self) -> Vec<Entry> {
        steps(&json!(self.entries))
    }

    /// As `fixtures/queue_orders.json` has its orders.
    fn example(&self, what: &str) -> Value {
        let mut order = made(&self.now());
        order["what"] = json!(what);
        order["washes"] = json!(self.washes);
        order["dries"] = json!(self.dries);
        order["shop_queues"] = shop_queues();
        order["things"] = self.things.clone();
        order["additions"] = json!([]);
        order["sold_ms"] = json!(0);
        order["entries"] = json!(self.entries);
        order
    }
}

fn number(id: Uuid) -> u64 {
    id.as_u128() as u64
}

fn thing_json(thing: &Thing) -> Value {
    match thing {
        Thing::Run(run) => json!({ "run": run.kind, "no": run.no }),
        Thing::Piece(piece) => json!({ "line": number(piece.line), "piece": piece.no }),
    }
}

/// Some of `all`, at least one.
fn some<T: Clone>(rng: &mut StdRng, all: &[T]) -> Vec<T> {
    let one = rng.random_range(0..all.len());
    let others = (0..all.len()).filter(|no| *no == one || rng.random_bool(0.4));
    others.map(|no| all[no].clone()).collect()
}

/// A mark in one of the owner's queues, as anyone may have made it, fitting or not.
fn any_mark(rng: &mut StdRng, now: &OrderNow, entry: &mut Value) {
    let part = one_of(rng, &now.queues);
    let queue = number(part.queue);
    let own: &[u64] = match queue {
        100 => &[101, 100],
        200 => &[201, 202, 204, 203],
        _ => &[301],
    };
    let thing = one_of(rng, &part.things);
    let from = match thing.at {
        At::Step(id) if rng.random_bool(0.85) => number(id),
        _ => one_of(rng, own),
    };
    let to = one_of(rng, own);
    if queue == 100 && rng.random_bool(0.3) {
        // As the app from before 028 sends it.
        entry["step"] = json!(one_of(rng, &["started", "finished"]));
        return;
    }
    entry["queue_id"] = json!(queue);
    entry["from_step_id"] = json!(from);
    if own.len() == 1 || rng.random_bool(0.4) {
        entry["step"] = json!("finished");
        entry["step_name"] = json!("Ready");
    } else {
        entry["step"] = json!("started");
        entry["to_step_id"] = json!(to);
        entry["step_name"] = json!(format!("Step {to}"));
    }
    let same: Vec<_> = part.things.iter().filter(|t| t.at == thing.at).collect();
    let things = some(rng, &same);
    let things = things.iter().map(|t| thing_json(&Thing::Piece(t.piece)));
    entry["things"] = things.collect();
}

fn any_release(rng: &mut StdRng, now: &OrderNow, entry: &mut Value) {
    entry["step"] = json!("released");
    entry["reason"] = json!("in a hurry");
    if rng.random_bool(0.8) {
        let things = some(rng, &now.things());
        entry["things"] = things.iter().map(thing_json).collect();
    }
}

fn any_undo(rng: &mut StdRng, now: &OrderNow, before: &[Value], entry: &mut Value) {
    let pieces = now.queues.iter().flat_map(|p| &p.things);
    let mut next: Vec<Uuid> = pieces.filter_map(|t| t.undoes_next).collect();
    next.extend(now.laundry.as_ref().and_then(|part| part.undoes_next));
    next.extend(now.releases.iter().map(|release| release.entry));
    let undoes = if next.is_empty() || rng.random_bool(0.2) {
        rng.random_range(1..=before.len() as u64)
    } else {
        number(one_of(rng, &next))
    };
    entry["step"] = json!("undo");
    entry["undoes"] = json!(undoes);
    entry["reason"] = json!("wrong order");
    let of = &before[undoes as usize - 1];
    let moved = ["started", "finished"].contains(&of["step"].as_str().unwrap());
    if let Some(things) = of["things"].as_array()
        && moved
        && rng.random_bool(0.4)
    {
        entry["things"] = json!(some(rng, things));
    }
}

/// One step on a wash or a dry.
fn any_run_step(rng: &mut StdRng, now: &OrderNow, entry: &mut Value) {
    if now.runs.is_empty() || rng.random_bool(0.2) {
        entry["step"] = json!("packed");
        return;
    }
    let run = one_of(rng, &now.runs).run;
    let steps = [
        "put_in", "put_in", "move", "take_out", "take_out", "not_done",
    ];
    let step = one_of(rng, &steps);
    entry["step"] = json!(step);
    entry["run"] = json!({ "kind": run.kind, "no": run.no });
    match step {
        "put_in" | "move" => entry["machine"] = json!(rng.random_range(1..4)),
        "not_done" => entry["reason"] = json!("not wanted"),
        _ => {}
    }
}

/// `late`: some of its steps reach the server after later ones.
fn any_order(rng: &mut StdRng, late: bool) -> Generated {
    let mut things = Vec::new();
    for line in 1..=rng.random_range(1..4) {
        let queues = one_of(
            rng,
            &[vec![100], vec![200], vec![200], vec![300], vec![200, 300]],
        );
        for piece in 1..=rng.random_range(1..4) {
            things.push(json!({ "thing": { "line": line, "piece": piece }, "queues": queues }));
        }
    }
    let mut order = Generated {
        washes: rng.random_range(0..3),
        dries: rng.random_range(0..3),
        things: json!(things),
        entries: Vec::new(),
    };
    let mut ts_ms = 0;
    for id in 1..=rng.random_range(4..16) {
        ts_ms += rng.random_range(1..4) * 5;
        let now = order.now();
        let mut entry = json!({
            "id": id,
            "submission": format!("s{id:02}"),
            "position": 0,
            "ts_ms": ts_ms,
            "arrived_ms": ts_ms + if late { one_of(rng, &[0, 0, 0, 25]) } else { 0 },
        });
        match rng.random_range(0..10) {
            0..=4 => any_mark(rng, &now, &mut entry),
            5..=6 => any_run_step(rng, &now, &mut entry),
            7 => any_release(rng, &now, &mut entry),
            _ if id == 1 => any_mark(rng, &now, &mut entry),
            _ => any_undo(rng, &now, &order.entries, &mut entry),
        }
        order.entries.push(entry);
    }
    order
}

/// 200 orders for the app's replay.
#[test]
fn f028_sc006_the_app_makes_the_same_of_generated_orders() {
    let rng = &mut StdRng::seed_from_u64(28);
    let orders = (1..=200).map(|n| {
        let order = any_order(rng, true);
        order.example(&format!("generated {n}")).to_string()
    });
    let orders: Vec<String> = orders.collect();
    let made = format!("{{\"orders\":[\n{}\n]}}\n", orders.join(",\n"));
    if std::env::var_os("WRITE_EXAMPLES").is_some() {
        std::fs::write(FILE, &made).unwrap();
    }
    let kept = std::fs::read_to_string(FILE).unwrap();
    assert!(made == kept, "run this test with WRITE_EXAMPLES=1");
    assert_eq!(f014_examples::agree(&kept), 200);
}

/// Where each single item of the order is, by its queue: its step, and what released it.
fn places(now: &OrderNow) -> BTreeMap<(Uuid, String), (At, Option<Uuid>)> {
    let of = |part: &QueuePart| {
        let queue = part.queue;
        let things = part.things.iter();
        let place = move |t: &ThingNow| {
            let name = format!("{:?}", t.piece);
            ((queue, name), (t.at, t.released))
        };
        things.map(place).collect::<Vec<_>>()
    };
    now.queues.iter().flat_map(of).collect()
}

/// The queue and the single items that `entry` names; None when it names none.
fn names(entry: &Entry, all: &[Entry]) -> Option<(Option<Uuid>, Vec<Piece>)> {
    match &entry.step {
        Step::Started(Mark { queue, things, .. }) | Step::Finished(Mark { queue, things, .. }) => {
            Some((*queue, things.clone()?))
        }
        Step::Released { things, .. } => {
            let pieces = things.as_ref()?.iter().filter_map(|thing| match thing {
                Thing::Piece(piece) => Some(*piece),
                Thing::Run(_) => None,
            });
            Some((None, pieces.collect()))
        }
        Step::Undo { undoes, things } => {
            let of = names(all.iter().find(|e| e.id == *undoes)?, all)?;
            let Some(things) = things else {
                return Some(of);
            };
            let pieces = things.iter().filter_map(|thing| match thing {
                Thing::Piece(piece) => Some(*piece),
                Thing::Run(_) => None,
            });
            Some((of.0, pieces.collect()))
        }
        _ => Some((None, Vec::new())),
    }
}

#[test]
fn f028_sc006_what_is_in_the_shop_is_all_that_was_not_released() {
    let rng = &mut StdRng::seed_from_u64(6);
    let (mut moved, mut partly) = (0, 0);
    for n in 1..=400 {
        let order = any_order(rng, false);
        let (sold, entries) = (order.sold(), order.steps());
        let mut was = replay(&sold, &[], &[]);
        for count in 1..=entries.len() {
            let now = replay(&sold, &[], &entries[..count]);
            let entry = &entries[count - 1];
            let out: Vec<Thing> = now.releases.iter().flat_map(|r| r.things.clone()).collect();
            let left = now.left();
            assert!(
                left.iter().all(|thing| !out.contains(thing)),
                "{n}: {entry:?}"
            );
            assert_eq!(left.len() + out.len(), now.things().len(), "{n}: {entry:?}");
            assert_eq!(now.things(), was.things(), "{n}: {entry:?}");
            assert_eq!(
                now.stage == Stage::Released,
                left.is_empty(),
                "{n}: {entry:?}"
            );
            partly += usize::from(!out.is_empty() && !left.is_empty());

            let (before, after) = (places(&was), places(&now));
            let changed = after.iter().filter(|(of, at)| before[of] != **at);
            let changed: Vec<_> = changed.map(|(of, _)| of).collect();
            moved += changed.len();
            if let Some((queue, pieces)) = names(entry, &entries) {
                let named: Vec<String> = pieces.iter().map(|p| format!("{p:?}")).collect();
                for (of, piece) in changed {
                    let fits = queue.is_none_or(|queue| queue == *of);
                    assert!(
                        fits && named.contains(piece),
                        "{n}: {entry:?} moved {piece}"
                    );
                }
            }
            was = now;
        }
    }
    assert!(
        moved > 500 && partly > 100,
        "{moved} moved, {partly} partly"
    );
}

/// A change of the steps of Shoes that the owner may save at `ms`.
fn changed(rng: &mut StdRng, sold: &Sold, ms: i64) -> Sold {
    let mut sold = sold.clone();
    let shoes = &mut sold.queues[1];
    let first = shoes.first();
    let in_use = |s: &OwnStep| s.removed_ms.is_none();
    match rng.random_range(0..4) {
        0 => {
            let mut own: Vec<_> = shoes.steps.iter().filter(|s| in_use(s)).collect();
            own.sort_by_key(|s| s.place);
            let no = rng.random_range(1..own.len());
            let (gone, before) = (own[no].id, own[no - 1].id);
            let step = shoes.steps.iter_mut().find(|s| s.id == gone).unwrap();
            (step.removed_ms, step.before) = (Some(ms), Some(before));
        }
        1 => shoes.steps.iter_mut().for_each(|s| s.name.push('!')),
        2 => shoes.steps.push(OwnStep {
            id: Uuid::from_u128(299),
            name: "Drying again".to_owned(),
            place: 9,
            removed_ms: None,
            before: None,
        }),
        _ => {
            let mut places: Vec<i64> = (1..shoes.steps.len() as i64).collect();
            places.reverse();
            let others = shoes.steps.iter_mut().filter(|s| s.id != first);
            others.zip(places).for_each(|(s, place)| s.place = place);
        }
    }
    sold
}

#[test]
fn f028_sc004_no_change_of_the_steps_loses_a_mark_or_moves_an_item_ahead() {
    let rng = &mut StdRng::seed_from_u64(4);
    let mut back = 0;
    for n in 1..=400 {
        let order = any_order(rng, true);
        let (sold, entries) = (order.sold(), order.steps());
        let was = order.now();
        let new = changed(rng, &sold, 1_000);
        let now = replay(&new, &[], &entries);
        assert_eq!(now.releases, was.releases, "{n}");
        assert_eq!(now.left(), was.left(), "{n}");
        // Why one has no effect is said with the steps of now.
        let known = |now: &OrderNow| -> Vec<_> {
            let of = entries.iter().filter_map(|e| now.outcome(e.id));
            of.map(|o| std::mem::discriminant(&o)).collect()
        };
        assert_eq!(known(&now), known(&was), "{n}");
        assert_eq!(known(&now).len(), entries.len(), "{n}: every mark is there");
        let (before, after) = (places(&was), places(&now));
        assert_eq!(
            before.keys().collect::<BTreeSet<_>>(),
            after.keys().collect()
        );
        for (of, (at, released)) in &after {
            let (at_before, released_before) = &before[of];
            assert_eq!(released, released_before, "{n}");
            if at == at_before {
                continue;
            }
            let queue = &new.queues[1];
            let At::Step(id) = at_before else {
                panic!("{n}: {of:?} was Ready");
            };
            let gone = queue.steps.iter().find(|s| s.id == *id).unwrap();
            assert_eq!(gone.removed_ms, Some(1_000), "{n}: {of:?}");
            assert_eq!(At::Step(gone.before.unwrap()), *at, "{n}: {of:?}");
            assert!(queue.place(*at) < gone.place, "{n}: {of:?}");
            back += 1;
        }
    }
    assert!(back > 10, "{back} went back a step");
}

/// Two tablets, with and without a connection, mark, release and undo: the Queue has every order with
/// something in the shop and no other, by a list kept here.
#[laravel::test]
async fn f028_sc006_the_queue_has_what_two_tablets_left_in_the_shop(app: Application) {
    let o = Orders::on(&app).await;
    second_tablet(o.kit()).await;
    let ben = sign_in_on(&app, SECOND_TOKEN, "ben").await;
    app.travel(3.hours());
    let rng = &mut StdRng::seed_from_u64(2);
    let own = ["To do", "Cleaning", "Drying", "Ready"];
    let (mut some_out, mut all_out) = (0, 0);
    for number in 1..=12 {
        o.sold(number, &[o.pairs(3)]).await;
        // The step of each pair, and whether it is out.
        let mut pairs = [(0_usize, false); 3];
        for _ in 0..rng.random_range(2..9) {
            let named: Vec<usize> = some(rng, &[0, 1, 2]);
            let things: Vec<Value> = named.iter().map(|no| item(1, *no as i64 + 1)).collect();
            let step = if rng.random_bool(0.35) {
                named.iter().for_each(|no| pairs[*no].1 = true);
                release_because(&things, "In a hurry")
            } else {
                let from = rng.random_range(0..3);
                let to = rng.random_range(from + 1..4);
                for no in &named {
                    if pairs[*no] == (from, false) {
                        pairs[*no].0 = to;
                    }
                }
                goes(&o.shoes, own[from], own[to], &things)
            };
            let (seq, ms) = o.next();
            let ms = ms + 60 * MINUTE;
            let (by, token) = match rng.random_bool(0.5) {
                true => (&ben, SECOND_TOKEN),
                false => (&o.f.ana, PHONE_TOKEN),
            };
            let order = order(number).await.order.id;
            let data = json!({ "order": { "id": order }, "steps": [step] });
            let record = by.record(seq, "queue", ms, data);
            assert_eq!(outcomes_from(&app, token, &[record]).await, ["stored"]);
        }
        let want = pairs.map(|(at, out)| if out { "out" } else { own[at] });
        assert_eq!(o.steps_in(&o.shoes, number).await, want, "order {number}");
        let all = pairs.iter().all(|(_, out)| *out);
        let row = o.row("orders", number).await;
        assert_eq!(row.is_none(), all, "order {number}: {pairs:?}");
        all_out += usize::from(all);
        some_out += usize::from(!all && pairs.iter().any(|(_, out)| *out));
    }
    assert!(
        some_out > 1 && all_out > 1,
        "{some_out} partly, {all_out} out"
    );
    assert_history_agrees().await;
}
