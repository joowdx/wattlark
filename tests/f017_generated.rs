//! 017 over generated days: no load goes in a running machine without a word about it, and what was
//! said changes nothing in the sold-against-counted check.

mod f004_common;
mod f014_days;
mod f014_tablet;
#[path = "f017_common/meters.rs"]
mod meters;

use app::actions::reconciliations::{Period, Totals, Verdict};
use app::models::{Machine, MachineKind, Running};
use app::services::PollState;
use f014_days::{DAY, MIN, Said, checked, day, rows, whole};
use f014_tablet::f010::f003 as f003_common;
use f014_tablet::{
    Signed, f010, hour, laundry, marks, marks_now, opening, order, outcomes, put_in,
};
use laravel::testing::prelude::*;
use meters::{Metered, metered};
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use serde_json::{Value, json};

const SEC: i64 = 1_000;
const ORDERS: i64 = 50;

/// A washer that starts, ends and loses its meter at random.
struct Washer {
    on: Metered,
    started: Option<i64>,
    seen: bool,
}

impl Washer {
    async fn changes(&mut self, app: &Application, rng: &mut StdRng, at_ms: i64) {
        if rng.random_bool(0.4) {
            self.started = match self.started {
                None => Some(self.on.starts(at_ms).await),
                Some(started) => {
                    self.on.ends(started, at_ms).await;
                    None
                }
            };
        }
        if rng.random_bool(0.2) {
            self.seen = !self.seen;
            match self.seen {
                true => self.on.is(app, PollState::Recording, None, at_ms).await,
                false => self.on.goes_offline(app, at_ms).await,
            }
        }
    }

    fn runs(&self) -> bool {
        self.seen && self.started.is_some()
    }
}

/// Marks `step` on order `number` as the app does, answering what it is asked; whether it was asked
/// about a machine that runs.
async fn marked(
    app: &Application,
    ana: &Signed,
    rng: &mut StdRng,
    number: i64,
    mut step: Value,
) -> bool {
    let mut asked = false;
    loop {
        let state = order(number).await;
        let data = marks_now(&state, std::slice::from_ref(&step));
        let answer = f010::record(app, &ana.token, "queue", data).await.json();
        let result = &answer["results"][0];
        let either = |rng: &mut StdRng, words: [&str; 2]| json!(words[rng.random_range(0..2)]);
        match result["body"]["code"].as_str() {
            Some("machine_running") => {
                assert!(!asked, "asked again: {step}");
                asked = true;
                step["running"] = either(rng, ["in_it", "stopped"]);
            }
            Some("machine_taken") => step["others"] = either(rng, ["together", "taken_out"]),
            _ => {
                assert_eq!(result["result"], "stored", "{answer}");
                return asked;
            }
        }
        let left = order(number).await.entries.len();
        assert_eq!(left, state.entries.len(), "a refusal left something behind");
    }
}

#[laravel::test]
async fn f017_sc001_no_load_goes_in_a_running_machine_unsaid(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let washer2 = Machine::factory()
        .recycle(&kit.pos.shop)
        .state(|m, _| m.name("Washer 2").kind(MachineKind::Washer))
        .create()
        .await
        .unwrap();
    let mut washers = Vec::new();
    for machine in [&kit.pos.washer, &washer2] {
        washers.push(Washer {
            on: metered(&app, &kit.pos.shop, machine, from).await,
            started: None,
            seen: true,
        });
    }
    let sold = |n: i64| ana.record(n + 1, "sale", from + n * SEC, laundry(&kit, 1, n, 2, 0));
    let mut records = vec![ana.record(1, "shift_open", from, opening())];
    records.extend((1..=ORDERS).map(sold));
    for sent in records.chunks(50) {
        let all = outcomes(&app, sent).await;
        assert!(all.iter().all(|o| o == "stored"), "{all:?}");
    }

    let rng = &mut StdRng::seed_from_u64(17);
    let mut seq = ORDERS + 1;
    let (mut asked, mut waited_on_running) = (0, 0);
    for n in 1..=ORDERS {
        for no in 1..=2 {
            let at = from + 5 * MIN + (n * 2 + no) * 10 * SEC;
            for washer in &mut washers {
                washer.changes(&app, rng, at).await;
            }
            let washer = &washers[rng.random_range(0..2)];
            let step = put_in("washer", no, washer.on.machine.id);
            if rng.random_bool(0.3) {
                seq += 1;
                let waited = [ana.record(seq, "queue", at, marks(n + 1, &[step]))];
                assert_eq!(outcomes(&app, &waited).await, ["stored"]);
                waited_on_running += i64::from(washer.runs());
                continue;
            }
            let was_asked = marked(&app, &ana, rng, n, step).await;
            assert_eq!(was_asked, washer.runs(), "order {n}, wash {no}");
            asked += i64::from(was_asked);
        }
    }
    assert!(asked > 10, "only {asked} loads on a running machine");
    assert!(
        waited_on_running > 3,
        "only {waited_on_running} that waited"
    );
}

const ANSWERS: [Said; 4] = [
    |_| None,
    |_| Some(Running::InIt),
    |_| Some(Running::Stopped),
    |ms| [None, Some(Running::InIt), Some(Running::Stopped)][(ms / MIN % 3) as usize],
];

#[laravel::test]
async fn f017_fr010_the_check_is_the_same_whatever_was_said(app: Application) {
    let k = f004_common::kit(&app).await;
    let first = k.at("00:00");
    k.clock.advance(6 * DAY);
    let mut days: Vec<Vec<(Totals, Vec<_>)>> = Vec::new();
    for (n, said) in (0..).zip(ANSWERS) {
        let start = first + n * DAY;
        // The same day each time, but for the answers.
        let shifts = day(&k, &mut StdRng::seed_from_u64(17), start, said).await;
        let periods = shifts.into_iter().map(Period::Shift).chain([whole(start)]);
        let mut seen = Vec::new();
        for period in periods {
            let r = checked(&k, period).await;
            let row = |r: &app::actions::reconciliations::MachineRow| {
                (r.machine.name.clone(), r.sold, r.counted, r.verdict)
            };
            let rows: Vec<(String, i64, i64, Verdict)> = rows(&r).map(row).collect();
            seen.push((r.totals.clone(), rows));
        }
        days.push(seen);
    }
    assert!(days[0].iter().any(|(totals, _)| totals.sold > 0));
    for day in &days[1..] {
        assert_eq!(day, &days[0]);
    }
}
