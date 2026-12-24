//! 014 over generated days, stored and read back: a load marked every time matches wherever it was
//! sold, and a cycle nobody recorded always shows.

mod f003_common;
mod f004_common;

use app::actions::reconciliations::{MachineRow, Period, Reconciliation, Verdict, reconcile};
use app::models::{Machine, MachineKind, Order, Outcome, QueueStep, ReconciliationInputs, Sale};
use app::services::Clock;
use f003_common::queue::{Step, order_of};
use f004_common::{Kit, close_shift, kit, open_shift, sale};
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

const MIN: i64 = 60_000;
const HOUR: i64 = 60 * MIN;
const DAY: i64 = 24 * HOUR;
const GRACE: i64 = 15 * MIN;
const DAYS: i64 = 6;

struct Machines<'a> {
    kit: &'a Kit,
    /// Until when each is taken.
    busy: Vec<(&'a Machine, i64)>,
}

impl<'a> Machines<'a> {
    fn new(kit: &'a Kit) -> Self {
        let all = [&kit.washer1, &kit.washer2, &kit.dryer1];
        Self {
            kit,
            busy: all.map(|m| (m, 0)).to_vec(),
        }
    }

    /// The machine of `kind` free first, taken for a cycle that starts at `from` or later.
    async fn run(&mut self, rng: &mut StdRng, kind: MachineKind, from: i64) -> (Uuid, i64, i64) {
        let of_kind = self.busy.iter_mut().filter(|(m, _)| m.kind == kind);
        let (machine, until) = of_kind.min_by_key(|(_, until)| *until).unwrap();
        let put_in = from.max(*until) + rng.random_range(1..20) * MIN;
        let started = put_in + rng.random_range(0..3) * MIN;
        *until = started + rng.random_range(25..60) * MIN;
        cycle(self.kit, machine, started, *until).await;
        (machine.id, put_in, *until)
    }
}

async fn cycle(k: &Kit, m: &Machine, started: i64, ended: i64) {
    let text = |ms| app::support::shop_time::local_text(ms, &k.p.shop.time_zone).unwrap();
    k.cycle(m, &text(started), &text(ended)).await;
}

/// Three shifts, the last loads of each washed in the next or after the last one, some put in the
/// wrong machine and corrected, some sales voided before anything was done.
async fn day(k: &Kit, rng: &mut StdRng, start: i64) -> Vec<Uuid> {
    let mut machines = Machines::new(k);
    let mut shifts = Vec::new();
    let mut opened = start + 7 * HOUR;
    for user in [&k.p.ana, &k.p.ben, &k.p.ana] {
        let closed = opened + 3 * HOUR;
        let shift = open_shift(k.p.shop.id, user, opened).await;
        for _ in 0..rng.random_range(2..5) {
            let at = opened + rng.random_range(0..175) * MIN;
            let kind = [MachineKind::Washer, MachineKind::Dryer][rng.random_range(0..2)];
            let item = match kind {
                MachineKind::Washer => &k.p.wash,
                MachineKind::Dryer => &k.p.dry,
            };
            let runs = rng.random_range(1..3);
            let sale = sale(&shift, item, None, runs, at).await;
            let order = order_of(&sale).await;
            if rng.random_bool(0.15) {
                k.void(
                    &sale,
                    Some((Outcome::Approve, "2026-12-01T10:00")),
                    "2026-12-01T09:00",
                )
                .await;
                continue;
            }
            for no in 1..=runs {
                let (machine, put_in, _) = machines.run(rng, kind, at).await;
                mark(k, rng, &(&sale, &order), (kind, no), machine, put_in).await;
            }
        }
        shifts.push(close_shift(&shift, closed).await.id);
        opened = closed + GRACE + MIN;
    }
    shifts
}

async fn mark(
    k: &Kit,
    rng: &mut StdRng,
    (sale, order): &(&Sale, &Order),
    run: (MachineKind, i64),
    machine: Uuid,
    ts_ms: i64,
) {
    let wrong = run.0 == MachineKind::Washer && rng.random_bool(0.3);
    let other = [&k.washer1, &k.washer2]
        .into_iter()
        .find(|m| m.id != machine);
    let first = other.filter(|_| wrong).map_or(machine, |m| m.id);
    let step = |step, machine| Step {
        run: Some(run),
        machine: Some(machine),
        ..Step::new(step)
    };
    step(QueueStep::PutIn, first).save(sale, order, ts_ms).await;
    if first != machine {
        let later = ts_ms + rng.random_range(1..300) * MIN;
        step(QueueStep::Move, machine)
            .save(sale, order, later)
            .await;
    }
}

async fn checked(k: &Kit, period: Period) -> Reconciliation {
    let now = k.clock.wall_ms();
    let inputs = ReconciliationInputs::load(k.p.shop.id, &period, GRACE, now)
        .await
        .unwrap();
    reconcile(&inputs, &period, GRACE, now)
}

fn whole(from: i64) -> Period {
    Period::Days {
        from_ms: Some(from),
        to_ms: Some(from + DAY),
        attendant: None,
    }
}

fn rows(r: &Reconciliation) -> impl Iterator<Item = &MachineRow> {
    r.rows.iter().chain(&r.no_shift)
}

#[laravel::test]
async fn f014_sc004_every_load_marked_matches_in_whichever_shift(app: Application) {
    let k = kit(&app).await;
    let first = k.at("00:00");
    k.clock.advance((DAYS + 2) * DAY);
    let rng = &mut StdRng::seed_from_u64(14);
    let (mut sold, mut outside) = (0, 0);
    for n in 0..DAYS {
        let start = first + n * DAY;
        let shifts = day(&k, rng, start).await;
        for shift in shifts {
            let r = checked(&k, Period::Shift(shift)).await;
            assert!(rows(&r).all(|r| r.verdict == Verdict::Matches), "{r:#?}");
        }
        let r = checked(&k, whole(start)).await;
        assert!(rows(&r).all(|r| r.verdict == Verdict::Matches), "{r:#?}");
        assert_eq!((r.waiting.washes, r.waiting.dries), (0, 0));
        sold += r.totals.sold;
        outside += r.no_shift.len();
    }
    assert!(sold > 40, "only {sold} loads");
    assert!(outside > 0, "none was washed after the last shift");
}

#[laravel::test]
async fn f014_sc005_a_cycle_nobody_recorded_always_shows(app: Application) {
    let k = kit(&app).await;
    let first = k.at("00:00");
    k.clock.advance((DAYS + 2) * DAY);
    let rng = &mut StdRng::seed_from_u64(41);
    for n in 0..DAYS {
        let start = first + n * DAY;
        day(&k, rng, start).await;
        let machine = [&k.washer1, &k.washer2, &k.dryer1][rng.random_range(0..3)];
        let at = start + rng.random_range(7 * 60..22 * 60) * MIN;
        cycle(&k, machine, at, at + 30 * MIN).await;

        let r = checked(&k, whole(start)).await;
        let wrong: Vec<&MachineRow> = rows(&r).filter(|r| r.verdict != Verdict::Matches).collect();
        assert_eq!(wrong.len(), 1, "day {n}: {r:#?}");
        assert_eq!(wrong[0].machine.id, machine.id);
        assert_eq!(
            (wrong[0].verdict, wrong[0].by),
            (Verdict::MoreCounted, Some(1))
        );
    }
}
