//! 014 SC-007 over generated days: a day sent at once and the same day sent after random waits give
//! the same orders, stages, money and check.

use crate::f014_tablet;

use app::actions::reconciliations::{MachineRow, Period, reconcile};
use app::models::{
    ApplianceProfile, Cycle, CycleClosing, Fitting, Machine, MachineKind, Meter, Order,
    ReconciliationInputs, Shift, Witness,
};
use app::services::order_states;
use app::support::fake::channel_of;
use app::support::now_ms;
use f014_tablet::f010::{PHONE_TOKEN, only};
use f014_tablet::f013::{
    SECOND_TOKEN, ask_from, counted, outcomes_from, second_tablet, shift_of, sign_in_on,
};
use f014_tablet::*;
use laravel::db;
use laravel::model::create;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use serde_json::{Value, json};

const DAYS: i64 = 4;
const DAY: i64 = 24 * 60 * MINUTE;
const GRACE: i64 = 15 * MINUTE;
const TABLETS: [&str; 2] = [PHONE_TOKEN, SECOND_TOKEN];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Load {
    Waiting,
    In(Uuid),
    Over,
}

/// An order as the attendants see it.
#[derive(Clone)]
struct Laundry {
    tablet: usize,
    sold: usize,
    paid: Option<usize>,
    washes: Vec<Load>,
    dries: Vec<Load>,
    packed: bool,
    released: bool,
}

enum Act {
    Open,
    Close { opened: usize },
    Sell { order: usize, later: bool },
    Pay { order: usize, shift: usize },
    Mark { order: usize, step: Value },
    Undo { order: usize, of: usize },
}

/// One record of a tablet, `at` minutes into the day.
struct Event {
    at: i64,
    tablet: usize,
    act: Act,
    /// What the other tablet did that this one's attendant had to know.
    needs: Vec<usize>,
}

/// Two shifts, one on each tablet; both attendants mark any order.
struct Plan {
    washers: Vec<Uuid>,
    dryers: Vec<Uuid>,
    orders: Vec<Laundry>,
    events: Vec<Event>,
    shift: usize,
    now: i64,
}

impl Plan {
    fn new(kit: &Kit, washer2: Uuid, rng: &mut StdRng) -> (Self, usize) {
        let mut plan = Self {
            washers: vec![kit.pos.washer.id, washer2],
            dryers: vec![kit.pos.dryer.id],
            orders: Vec::new(),
            events: Vec::new(),
            shift: 0,
            now: 0,
        };
        plan.add(rng, 0, Act::Open, &[]);
        for n in 0..60 {
            if n == 30 {
                plan.add(rng, 0, Act::Close { opened: 0 }, &[]);
                plan.shift = plan.add(rng, 1, Act::Open, &[]);
            }
            plan.anything(rng);
        }
        let working = plan.events.len();
        plan.now += 6 * 60;
        while plan.orders.iter().any(|o| !o.released) {
            plan.finishes(rng);
        }
        let opened = plan.shift;
        plan.add(rng, 1, Act::Close { opened }, &[]);
        (plan, working)
    }

    fn add(&mut self, rng: &mut StdRng, tablet: usize, act: Act, needs: &[usize]) -> usize {
        self.now += rng.random_range(3..12);
        let theirs = |n: &usize| self.events[*n].tablet != tablet;
        let needs = needs.iter().copied().filter(theirs).collect();
        let at = self.now;
        self.events.push(Event {
            at,
            tablet,
            act,
            needs,
        });
        self.events.len() - 1
    }

    fn anything(&mut self, rng: &mut StdRng) {
        let inside: Vec<usize> = self.unreleased();
        if inside.len() < 3 || rng.random_bool(0.15) {
            return self.sells(rng);
        }
        let order = inside[rng.random_range(0..inside.len())];
        if self.orders[order].paid.is_none() && rng.random_bool(0.2) {
            return self.pays(rng, order);
        }
        self.marks(rng, order, true);
    }

    fn finishes(&mut self, rng: &mut StdRng) {
        for order in self.unreleased() {
            if self.orders[order].packed && self.orders[order].paid.is_none() {
                self.pays(rng, order);
            }
            self.marks(rng, order, false);
        }
    }

    fn unreleased(&self) -> Vec<usize> {
        let inside = |n: &usize| !self.orders[*n].released;
        (0..self.orders.len()).filter(inside).collect()
    }

    fn sells(&mut self, rng: &mut StdRng) {
        let order = self.orders.len();
        let later = rng.random_bool(0.4);
        let tablet = self.events[self.shift].tablet;
        let sold = self.add(rng, tablet, Act::Sell { order, later }, &[]);
        let washes = rng.random_range(1..4);
        let dries = if rng.random_bool(0.6) { washes } else { 0 };
        self.orders.push(Laundry {
            tablet,
            sold,
            paid: (!later).then_some(sold),
            washes: vec![Load::Waiting; washes],
            dries: vec![Load::Waiting; dries],
            packed: false,
            released: false,
        });
    }

    fn pays(&mut self, rng: &mut StdRng, order: usize) {
        let shift = self.shift;
        let tablet = self.events[shift].tablet;
        let needs = [self.orders[order].sold];
        let paid = self.add(rng, tablet, Act::Pay { order, shift }, &needs);
        self.orders[order].paid = Some(paid);
    }

    /// One step that fits; with `mistakes`, also a step off the usual way or one taken back.
    fn marks(&mut self, rng: &mut StdRng, order: usize, mistakes: bool) {
        let mut fits = self.usual(order);
        if mistakes && (fits.is_empty() || rng.random_bool(0.2)) {
            fits.extend(self.unusual(order));
        }
        if fits.is_empty() {
            return;
        }
        let (step, after) = fits.swap_remove(rng.random_range(0..fits.len()));
        let theirs = self.orders[order].tablet;
        let tablet = if rng.random_bool(0.2) {
            1 - theirs
        } else {
            theirs
        };
        let mut needs = vec![after.sold];
        needs.extend(after.paid.filter(|_| after.released));
        let of = self.add(rng, tablet, Act::Mark { order, step }, &needs);
        let before = std::mem::replace(&mut self.orders[order], after);
        if mistakes && rng.random_bool(0.15) {
            self.add(rng, tablet, Act::Undo { order, of }, &needs);
            self.orders[order] = before;
        }
    }

    fn free(&self, machines: &[Uuid]) -> Option<Uuid> {
        let holds = |m: Uuid| {
            let mut loads = self
                .orders
                .iter()
                .flat_map(|o| o.washes.iter().chain(&o.dries));
            loads.any(|l| *l == Load::In(m))
        };
        machines.iter().copied().find(|m| !holds(*m))
    }

    fn usual(&self, order: usize) -> Vec<(Value, Laundry)> {
        let now = &self.orders[order];
        let mut fits = Vec::new();
        let mut fit = |step: Value, change: &dyn Fn(&mut Laundry)| {
            let mut after = now.clone();
            change(&mut after);
            fits.push((step, after));
        };
        for (n, load) in now.washes.iter().enumerate() {
            let no = n as i64 + 1;
            match (load, self.free(&self.washers)) {
                (Load::Waiting, Some(m)) => {
                    fit(put_in("washer", no, m), &|o| o.washes[n] = Load::In(m));
                }
                (Load::In(_), _) => fit(take_out("washer", no), &|o| o.washes[n] = Load::Over),
                _ => {}
            }
        }
        for (n, load) in now.dries.iter().enumerate() {
            let no = n as i64 + 1;
            match (load, self.free(&self.dryers)) {
                (Load::Waiting, Some(m)) if now.washes[n] != Load::Waiting => {
                    fit(put_in("dryer", no, m), &|o| {
                        o.washes[n] = Load::Over;
                        o.dries[n] = Load::In(m);
                    });
                }
                (Load::In(_), _) => fit(take_out("dryer", no), &|o| o.dries[n] = Load::Over),
                _ => {}
            }
        }
        let over = now
            .washes
            .iter()
            .chain(&now.dries)
            .all(|l| *l == Load::Over);
        if over && !now.packed {
            fit(step("packed"), &|o| o.packed = true);
        }
        if now.packed && now.paid.is_some() {
            fit(step("released"), &|o| o.released = true);
        }
        fits
    }

    /// Another machine, a load that is not done, or given back before it is ready.
    fn unusual(&self, order: usize) -> Vec<(Value, Laundry)> {
        let now = &self.orders[order];
        let mut fits = Vec::new();
        for (n, load) in now.washes.iter().enumerate() {
            let run = json!({ "kind": "washer", "no": n + 1 });
            let mut after = now.clone();
            let step = match (load, self.free(&self.washers)) {
                (Load::In(_), Some(m)) => {
                    after.washes[n] = Load::In(m);
                    json!({ "step": "move", "run": run, "machine_id": m })
                }
                (Load::Waiting, _) => {
                    after.washes[n] = Load::Over;
                    json!({ "step": "not_done", "run": run, "reason": "She took it home" })
                }
                _ => continue,
            };
            fits.push((step, after));
        }
        if now.paid.is_some() && !now.packed {
            let mut after = now.clone();
            let loads = after.washes.iter_mut().chain(&mut after.dries);
            loads.for_each(|l| *l = Load::Over);
            after.released = true;
            fits.push((because("released", "She is in a hurry"), after));
        }
        fits
    }

    /// The cycles of the loads put in for good, but for one in ten.
    fn cycles(&self, rng: &mut StdRng) -> Vec<(Uuid, i64)> {
        let undone = |n: usize| {
            let next = self.events.get(n + 1).map(|e| &e.act);
            matches!(next, Some(Act::Undo { of, .. }) if *of == n)
        };
        let mut cycles = Vec::new();
        for (n, event) in self.events.iter().enumerate() {
            let Act::Mark { step, .. } = &event.act else {
                continue;
            };
            if step["step"] == "put_in" && !undone(n) && rng.random_bool(0.9) {
                let machine = step["machine_id"].as_str().unwrap().parse().unwrap();
                cycles.push((machine, event.at * MINUTE + MINUTE / 2));
            }
        }
        cycles
    }

    /// When each of `part` arrives: after up to three hours, in the order of its tablet, and before
    /// the other tablet shows what came of it.
    fn arrivals(&self, rng: &mut StdRng, part: std::ops::Range<usize>) -> Vec<(i64, usize)> {
        let mut latest = [i64::MAX; 2];
        let mut known = vec![i64::MAX; self.events.len()];
        let mut arrivals = Vec::new();
        for n in part.rev() {
            let event = &self.events[n];
            for need in &event.needs {
                known[*need] = known[*need].min(event.at - 1);
            }
            let at = event.at + rng.random_range(2..180);
            let at = at.min(known[n]).min(latest[event.tablet]);
            latest[event.tablet] = at;
            arrivals.push((at, n));
        }
        arrivals.sort_unstable();
        arrivals
    }
}

/// A plan played at the shop from `start` on.
struct Play<'a> {
    app: &'a Application,
    kit: &'a Kit,
    plan: &'a Plan,
    signed: [Signed; 2],
    start: i64,
    /// The numbers of its records come after this one.
    seq: i64,
    /// The number of each order.
    numbers: Vec<i64>,
}

impl Play<'_> {
    fn key_of(&self, event: usize) -> i64 {
        self.seq + event as i64
    }

    fn ms(&self, at: i64) -> i64 {
        self.start + at * MINUTE
    }

    fn travel(&self, at: i64) {
        let to = Timestamp::from_millisecond(self.ms(at)).unwrap();
        self.app.travel_to(to);
    }

    /// The order as the tablet knows it: by its own record, or by what the server sent.
    async fn named(&self, order: usize, tablet: usize) -> Value {
        let laundry = &self.plan.orders[order];
        if laundry.tablet == tablet {
            json!({ "key": key(self.key_of(laundry.sold)) })
        } else {
            json!({ "id": f014_tablet::order(self.numbers[order]).await.order.id })
        }
    }

    async fn record(&self, n: usize) -> Value {
        let event = &self.plan.events[n];
        let total = |o: &Laundry| o.washes.len() as i64 * 6_000 + o.dries.len() as i64 * 5_000;
        let (kind, data) = match &event.act {
            Act::Open => ("shift_open", opening()),
            Act::Close { opened } => ("shift_close", counted(self.key_of(*opened), 53_000)),
            Act::Sell { order, later } => {
                let o = &self.plan.orders[*order];
                let shift = self.key_of(self.shift_at(n));
                let (washes, dries) = (o.washes.len() as i64, o.dries.len() as i64);
                let mut sale = laundry(self.kit, shift, self.numbers[*order], washes, dries);
                if *later {
                    sale["payment"] = json!("later");
                }
                ("sale", sale)
            }
            Act::Pay { order, shift } => {
                let mut data = paid(0, self.key_of(*shift));
                data["order"] = self.named(*order, event.tablet).await;
                data["amount_minor"] = json!(total(&self.plan.orders[*order]));
                ("payment", data)
            }
            Act::Mark { order, step } => {
                let order = self.named(*order, event.tablet).await;
                ("queue", json!({ "order": order, "steps": [step] }))
            }
            Act::Undo { order, of } => {
                let order = self.named(*order, event.tablet).await;
                let undoes = json!({ "key": key(self.key_of(*of)) });
                let step = json!({ "step": "undo", "undoes": undoes, "reason": "Wrong order" });
                ("queue", json!({ "order": order, "steps": [step] }))
            }
        };
        self.signed[event.tablet].record(self.key_of(n), kind, self.ms(event.at), data)
    }

    /// The shift open when `event` was made.
    fn shift_at(&self, event: usize) -> usize {
        let opened = |n: &usize| matches!(self.plan.events[*n].act, Act::Open);
        (0..event).rev().find(opened).unwrap()
    }

    async fn at_once(&mut self, part: std::ops::Range<usize>) {
        for n in part {
            let event = &self.plan.events[n];
            self.travel(event.at);
            let mut record = self.record(n).await;
            if let Act::Mark { order, .. } | Act::Undo { order, .. } = event.act {
                let state = order_of(self.numbers[order]).await;
                record["data"]["after"] = json!(state.entries.last().map(|e| e.id));
            }
            let token = &self.signed[event.tablet].token;
            let answer = ask_from(self.app, TABLETS[event.tablet], token, &record).await;
            only(&answer, "stored");
            if matches!(event.act, Act::Close { .. }) {
                // The closing signed its attendant out.
                let (tablet, name) = (event.tablet, ["ana", "ben"][event.tablet]);
                self.signed[tablet] = sign_in_on(self.app, TABLETS[tablet], name).await;
            }
        }
    }

    async fn after_waiting(&self, rng: &mut StdRng, part: std::ops::Range<usize>) {
        for (at, n) in self.plan.arrivals(rng, part) {
            self.travel(at);
            let sent = [self.record(n).await];
            let tablet = TABLETS[self.plan.events[n].tablet];
            assert_eq!(outcomes_from(self.app, tablet, &sent).await, ["stored"]);
        }
    }

    /// Orders, stages, money and check as the owner sees them `at` minutes into the day.
    async fn told(&self, at: i64) -> Vec<String> {
        self.travel(at);
        let mut told = Vec::new();
        for number in &self.numbers {
            let order = order_of(*number).await;
            let Some(sold) = order.entries.first() else {
                told.push("untouched".to_owned());
                continue;
            };
            assert!(sold.ts_ms >= self.start);
            for run in &order.now.runs {
                let put_in = run.put_in.map(|p| p.ms - self.start);
                told.push(format!(
                    "{:?} {:?} {:?} {put_in:?} {:?}",
                    run.run, run.state, run.machine, run.reason
                ));
            }
            for e in &order.entries {
                let (at, came) = (e.ts_ms - self.start, order.now.outcome(e.id));
                told.push(format!("{:?} {:?} {at} {came:?}", e.step, e.run()));
            }
            told.push(format!("{:?} owes {:?}", order.now.stage, order.owed_minor));
        }
        let day = Period::Days {
            from_ms: Some(self.start),
            to_ms: Some(self.start + DAY),
            attendant: None,
        };
        told.extend(self.checked(at, day).await);
        for (n, event) in self.plan.events.iter().enumerate() {
            if matches!(event.act, Act::Open) {
                let shift = shift_of(self.key_of(n)).await;
                let totals = Shift::totals(std::slice::from_ref(&shift)).await.unwrap();
                told.push(format!("cash {}", totals[&shift.id].cash_minor));
                told.extend(self.checked(at, Period::Shift(shift.id)).await);
            }
        }
        told
    }

    async fn checked(&self, at: i64, period: Period) -> Vec<String> {
        let (shop, now) = (self.kit.pos.shop.id, self.ms(at));
        let inputs = ReconciliationInputs::load(shop, &period, GRACE, now);
        let r = reconcile(&inputs.await.unwrap(), &period, GRACE, now);
        let row = |r: &MachineRow| {
            format!(
                "{} sold {} owed {} counted {} {:?} {:?}",
                r.machine.id, r.sold, r.owed, r.counted, r.verdict, r.by
            )
        };
        let mut told: Vec<String> = r.rows.iter().chain(&r.no_shift).map(row).collect();
        told.push(format!("waiting {} {}", r.waiting.washes, r.waiting.dries));
        let given_up = r.not_done.iter().map(|n| n.ts_ms - self.start);
        told.push(format!("not done {:?}", given_up.collect::<Vec<_>>()));
        told
    }
}

async fn order_of(number: i64) -> order_states::OrderState {
    let orders = Order::query().filter(Order::number.eq(number)).get().await;
    order_states::of(orders.unwrap()).await.unwrap().remove(0)
}

struct Shop {
    kit: Kit,
    meters: Vec<(Machine, Uuid)>,
    /// How many orders each tablet numbered.
    numbered: [i64; 2],
    played: i64,
    opened: i64,
}

impl Shop {
    async fn new() -> Self {
        let kit = f010::kit().await;
        second_tablet(&kit).await;
        let opened = now_ms() + DAY;
        let washer2 = Machine::factory()
            .recycle(&kit.pos.shop)
            .state(|m, _| m.name("Washer 2").kind(MachineKind::Washer))
            .create()
            .await
            .unwrap();
        let machines = [
            (kit.pos.washer.id, ("lg-front-loader", 2)),
            (washer2.id, ("lg-front-loader", 2)),
            (kit.pos.dryer.id, ("bench-dryer", 1)),
        ];
        let mut meters = Vec::new();
        for (id, (validated, version)) in machines {
            let profile = ApplianceProfile::shipped_id(validated, version);
            db::query!("UPDATE machines SET profile_id = {profile} WHERE id = {id}")
                .update()
                .await
                .unwrap();
            let machine = Machine::find_or_fail(id).await.unwrap();
            let meter = Meter::factory()
                .with_channels(1)
                .recycle(&kit.pos.shop)
                .create();
            let meter = meter.await.unwrap().id;
            create!(Fitting {
                shop_id: machine.shop_id,
                machine_id: machine.id,
                channel_id: channel_of(meter, 1),
                from_ms: opened,
            })
            .await
            .unwrap();
            meters.push((machine, meter));
        }
        Self {
            kit,
            meters,
            numbered: [0; 2],
            played: 0,
            opened,
        }
    }

    /// Two days after the last play, with the machines' cycles of the whole day.
    async fn play<'a>(
        &'a mut self,
        app: &'a Application,
        plan: &'a Plan,
        cycles: &[(Uuid, i64)],
    ) -> Play<'a> {
        let start = self.opened + self.played * 2 * DAY;
        self.played += 1;
        for (machine, at) in cycles {
            let (machine, meter) = self.meters.iter().find(|(m, _)| m.id == *machine).unwrap();
            let witness = Witness {
                shop_id: machine.shop_id,
                machine_id: machine.id,
                channel_id: channel_of(*meter, 1),
                profile_id: machine.profile_id,
                profile_validated: true,
            };
            let closing = CycleClosing {
                ended_ms: start + at + 2 * MINUTE,
                reason: None,
                energy_wh: 100.0,
                peak_w: 300.0,
            };
            Cycle::open(witness, start + at).await.unwrap();
            Cycle::close(machine.id, start + at, closing).await.unwrap();
        }
        app.travel_to(Timestamp::from_millisecond(start).unwrap());
        let signed = [
            sign_in_on(app, TABLETS[0], "ana").await,
            sign_in_on(app, TABLETS[1], "ben").await,
        ];
        let numbers = plan.orders.iter().map(|o| {
            self.numbered[o.tablet] += 1;
            o.tablet as i64 * 200 + self.numbered[o.tablet]
        });
        Play {
            app,
            plan,
            signed,
            start,
            seq: self.played * 1_000,
            numbers: numbers.collect(),
            kit: &self.kit,
        }
    }
}

#[laravel::test]
async fn f014_sc007_a_day_without_a_connection_ends_as_the_same_day_with_one(app: Application) {
    let mut shop = Shop::new().await;
    let rng = &mut StdRng::seed_from_u64(77);
    for n in 0..DAYS {
        let (plan, working) = Plan::new(&shop.kit, shop.meters[1].0.id, rng);
        let cycles = plan.cycles(rng);
        let (work, rest) = (0..working, working..plan.events.len());
        let evening = plan.events[working - 1].at + 5 * 60;
        let night = plan.now + 5 * 60;

        let mut online = shop.play(&app, &plan, &cycles).await;
        online.at_once(work.clone()).await;
        let by_evening = online.told(evening).await;
        online.at_once(rest.clone()).await;
        let by_night = online.told(night).await;

        let offline = shop.play(&app, &plan, &cycles).await;
        offline.after_waiting(rng, work).await;
        assert_eq!(offline.told(evening).await, by_evening, "day {n}, evening");
        offline.after_waiting(rng, rest).await;
        assert_eq!(offline.told(night).await, by_night, "day {n}, night");
    }
    assert_history_agrees().await;
}
