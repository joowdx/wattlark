//! Generated days of 014: loads sold in three shifts and washed in whichever, all marked.
#![allow(dead_code)]

use app::actions::reconciliations::{MachineRow, Period, Reconciliation, reconcile};
use app::models::{
    Machine, MachineKind, Order, Outcome, QueueStep, ReconciliationInputs, Running, Sale,
};
use app::services::Clock;
use laravel::str::Uuid;
use rand::RngExt;
use rand::rngs::StdRng;

use crate::f003_common::queue::{Step, order_of};
use crate::f004_common::{Kit, close_shift, open_shift, sale};

/// What is said about the machine of a load that goes in at a time.
pub type Said = fn(i64) -> Option<Running>;

pub const MIN: i64 = 60_000;
pub const HOUR: i64 = 60 * MIN;
pub const DAY: i64 = 24 * HOUR;
const GRACE: i64 = 15 * MIN;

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

pub async fn cycle(k: &Kit, m: &Machine, started: i64, ended: i64) {
    let text = |ms| app::support::shop_time::local_text(ms, &k.p.shop.time_zone).unwrap();
    k.cycle(m, &text(started), &text(ended)).await;
}

/// Three shifts, the last loads of each washed in the next or after the last one, some put in the
/// wrong machine and corrected, some sales voided before anything was done.
pub async fn day(k: &Kit, rng: &mut StdRng, start: i64, said: Said) -> Vec<Uuid> {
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
                let steps = Marks {
                    order: (&sale, &order),
                    run: (kind, no),
                    said,
                };
                steps.save(k, rng, machine, put_in).await;
            }
        }
        shifts.push(close_shift(&shift, closed).await.id);
        opened = closed + GRACE + MIN;
    }
    shifts
}

/// The steps of one load.
struct Marks<'a> {
    order: (&'a Sale, &'a Order),
    run: (MachineKind, i64),
    said: Said,
}

impl Marks<'_> {
    async fn save(&self, k: &Kit, rng: &mut StdRng, machine: Uuid, ts_ms: i64) {
        let wrong = self.run.0 == MachineKind::Washer && rng.random_bool(0.3);
        let other = [&k.washer1, &k.washer2]
            .into_iter()
            .find(|m| m.id != machine);
        let first = other.filter(|_| wrong).map_or(machine, |m| m.id);
        self.step(QueueStep::PutIn, first, ts_ms).await;
        if first != machine {
            let later = ts_ms + rng.random_range(1..300) * MIN;
            self.step(QueueStep::Move, machine, later).await;
        }
    }

    async fn step(&self, step: QueueStep, machine: Uuid, ts_ms: i64) {
        let step = Step {
            run: Some(self.run),
            machine: Some(machine),
            running: (self.said)(ts_ms),
            ..Step::new(step)
        };
        let (sale, order) = self.order;
        step.save(sale, order, ts_ms).await;
    }
}

pub async fn checked(k: &Kit, period: Period) -> Reconciliation {
    let now = k.clock.wall_ms();
    let inputs = ReconciliationInputs::load(k.p.shop.id, &period, GRACE, now)
        .await
        .unwrap();
    reconcile(&inputs, &period, GRACE, now)
}

pub fn whole(from: i64) -> Period {
    Period::Days {
        from_ms: Some(from),
        to_ms: Some(from + DAY),
        attendant: None,
    }
}

pub fn rows(r: &Reconciliation) -> impl Iterator<Item = &MachineRow> {
    r.rows.iter().chain(&r.no_shift)
}
