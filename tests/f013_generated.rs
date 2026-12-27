//! 013 SC-006 and AS6-7 over generated days: the same day gives the same money, units, variances and
//! verdicts whether each record was made with the server there or sent a day later; and shifts that
//! were open at once are checked against the machines as one.

use crate::f013_common;

use app::actions::reconciliations::{
    CycleIn, Inputs, MachineIn, MachineRow, Period, Reconciliation, RunIn, ShiftIn, reconcile,
};
use app::actions::sales::NewLine;
use app::actions::void_decisions;
use app::models::{
    ApplianceProfile, Cycle, CycleStatus, Fitting, Machine, MachineKind, Meter, Outcome,
    ReconciliationInputs, Sale, SaleState, Shift, StockEntry, StockType, VoidRequest,
};
use app::services::{shift_totals, stock_figures};
use app::support::fake::channel_of;
use app::support::now_ms;
use f013_common::f010::f003::queue::put_in;
use f013_common::f010::{Kit, kit};
use f013_common::{
    MINUTE, Signed, ask, by_gcash, counted, key, opening, outcomes, owner_sells_line, shift_of,
    sign_in, void_of,
};
use laravel::db;
use laravel::model::create;
use laravel::str::{Uuid, uuid7};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

const GRACE: i64 = 15 * MINUTE;

/// A small repeatable generator.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u64) -> i64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        ((self.0 >> 33) % sides) as i64
    }
}

/// What a machine check says of one machine.
type Verdicts = Vec<(String, i64, i64, i64, String)>;

fn verdicts(rows: &[MachineRow]) -> Verdicts {
    rows.iter()
        .map(|r| {
            let verdict = format!("{:?} {:?}", r.verdict, r.by);
            (r.machine.name.clone(), r.sold, r.voided, r.counted, verdict)
        })
        .collect()
}

async fn check(shop: Uuid, period: Period, now: i64) -> Reconciliation {
    let inputs = ReconciliationInputs::load(shop, &period, GRACE, now)
        .await
        .unwrap();
    reconcile(&inputs, &period, GRACE, now)
}

/// One meter per machine of the kit, each machine with a profile that was validated.
async fn metered(kit: &Kit) -> [(Machine, Uuid); 2] {
    let with_meter = async |machine: &Machine, profile: Uuid| {
        let meter = Meter::factory()
            .with_channels(1)
            .recycle(&kit.pos.shop)
            .create()
            .await
            .unwrap();
        create!(Fitting {
            shop_id: machine.shop_id,
            machine_id: machine.id,
            channel_id: channel_of(meter.id, 1),
            from_ms: 0,
        })
        .await
        .unwrap();
        let id = machine.id;
        db::query!("UPDATE machines SET profile_id = {profile} WHERE id = {id}")
            .update()
            .await
            .unwrap();
        (Machine::find_or_fail(id).await.unwrap(), meter.id)
    };
    [
        with_meter(
            &kit.pos.washer,
            ApplianceProfile::shipped_id("lg-front-loader", 2),
        )
        .await,
        with_meter(
            &kit.pos.dryer,
            ApplianceProfile::shipped_id("bench-dryer", 1),
        )
        .await,
    ]
}

/// The server counted a cycle of `machine` from `from_ms`, whatever the tablet did.
async fn cycle((machine, meter): &(Machine, Uuid), from_ms: i64) {
    create!(Cycle {
        shop_id: machine.shop_id,
        machine_id: machine.id,
        channel_id: channel_of(*meter, 1),
        profile_id: machine.profile_id,
        started_ms: from_ms,
        ended_ms: Some(from_ms + 2 * MINUTE),
        status: CycleStatus::Complete,
        incomplete_reason: None,
        spans_gap: false,
        boundary_uncertain: false,
        profile_not_validated: false,
        energy_wh: Some(120.0),
        peak_w: Some(480.0),
        created_ms: from_ms,
    })
    .await
    .unwrap();
}

/// One thing that happens in the generated day; each takes five minutes.
enum Step {
    Record(&'static str, Value),
    Cycle(usize),
}

/// A day in the numbers of a tablet whose next record is `first`: the same for the same dice.
fn day(kit: &Kit, dice: &mut Dice, first: i64) -> Vec<Step> {
    let soap = kit.product.id;
    let line = |item: Uuid, quantity: i64, price: i64| {
        json!([{ "item_id": item, "quantity": quantity,
                 "shown_minor": price }])
    };
    // The tablet has the numbers 1 to 200, half of them for each day.
    let bag = |seq: i64| seq - first + if first == 1 { 1 } else { 101 };
    let mut seq = first;
    let mut sales = vec![];
    let mut steps = vec![Step::Record("shift_open", opening())];
    for n in 0..24 {
        // So that the void and the counts are in every day.
        let step = match n {
            8 => 7,
            12 | 20 => 9,
            _ => dice.roll(10),
        };
        let (kind, data) = match step {
            0..=6 => {
                let quantity = 1 + dice.roll(3);
                let (lines, machine) = match dice.roll(3) {
                    0 => (line(kit.pos.wash.id, quantity, 6_000), Some(0)),
                    1 => (line(kit.pos.dry.id, quantity, 5_000), Some(1)),
                    _ => (line(soap, quantity, 1_500), None),
                };
                // Mostly the machine runs as often as it was sold.
                if let Some(machine) = machine {
                    let runs = quantity - i64::from(dice.roll(6) == 0);
                    steps.extend((0..runs).map(|_| Step::Cycle(machine)));
                }
                let gcash = dice.roll(4) == 0;
                let mut data = json!({
                    "shift": { "key": key(first) },
                    "payment": "cash",
                    "lines": lines,
                });
                if machine.is_some() {
                    data["order_number"] = json!(bag(seq));
                }
                if gcash {
                    by_gcash(kit, &mut data, &format!("GC{first:04}{n:04}"));
                }
                sales.push(seq + 1);
                ("sale", data)
            }
            7 => match sales.pop() {
                Some(sale) => ("void_request", void_of(sale)),
                None => continue,
            },
            8 => (
                "stock",
                json!({ "type": "stock_in",
                        "lines": [{ "item_id": soap, "quantity": 6 + dice.roll(20) }] }),
            ),
            _ => (
                "stock",
                json!({ "type": "count",
                        "lines": [{ "item_id": soap, "counted": 100 + dice.roll(6) }] }),
            ),
        };
        seq += 1;
        steps.push(Step::Record(kind, data));
    }
    steps.push(Step::Record("shift_close", counted(first, 200_000)));
    steps
}

/// What the owner reads of a day.
#[derive(Debug, PartialEq)]
struct Read {
    money: [i64; 6],
    difference: i64,
    variances: Vec<i64>,
    on_hand: i64,
    machines: Verdicts,
}

/// What was sold in the shift goes into its machine at once.
async fn put_in_all(kit: &Kit, shift: &Shift) {
    let sales = Sale::query().filter(Sale::shift_id.eq(shift.id));
    for sale in sales.get().await.unwrap() {
        for machine in [&kit.pos.washer, &kit.pos.dryer] {
            put_in(&sale, machine.id, sale.ts_ms).await;
        }
    }
}

async fn read(kit: &Kit, first: i64) -> Read {
    let shift = shift_of(first).await;
    put_in_all(kit, &shift).await;
    let totals = shift_totals::of(std::slice::from_ref(&shift)).await;
    let totals = &totals.unwrap()[&shift.id];
    let expected = totals
        .adjustment()
        .map_or(totals.expected_minor, |a| a.expected_now_minor);
    let mut entries = StockEntry::query()
        .filter(StockEntry::item_id.eq(kit.product.id))
        .get()
        .await
        .unwrap();
    stock_figures::in_order(&mut entries);
    let changes = stock_figures::changes(&entries);
    let of_day = entries.iter().filter(|e| e.ts_ms >= shift.opened_ms);
    let shop = kit.pos.shop.id;
    Read {
        money: [
            totals.cash_minor,
            totals.methods.of(kit.pos.gcash.method_id),
            totals.voided_minor,
            totals.pending_count,
            totals.after_closing.count,
            expected,
        ],
        difference: shift.counted_minor.unwrap() - expected,
        variances: of_day
            .filter(|e| e.r#type == StockType::Count)
            .map(|e| changes[&e.id])
            .collect(),
        on_hand: StockEntry::on_hand(kit.product.id).await.unwrap(),
        machines: verdicts(&check(shop, Period::Shift(shift.id), now_ms()).await.rows),
    }
}

/// The owner approves every void that has no answer yet.
async fn approve(kit: &Kit) {
    for request in VoidRequest::query().get().await.unwrap() {
        if request.decision().await.unwrap().is_none() {
            void_decisions::decide(&kit.pos.owner, &request, Outcome::Approve, None, now_ms())
                .await
                .unwrap();
        }
    }
}

/// The day as it goes with the server there: each record is answered when it is made.
async fn online(app: &Application, kit: &Kit, meters: &[(Machine, Uuid); 2], day: Vec<Step>) {
    let ana = sign_in(app, "ana").await;
    let mut seq = 0;
    for step in day {
        app.travel(5.minutes());
        match step {
            Step::Cycle(machine) => cycle(&meters[machine], now_ms()).await,
            Step::Record(kind, data) => {
                seq += 1;
                let answer = ask(app, &ana.token, &ana.record(seq, kind, now_ms(), data)).await;
                let result = answer.json()["results"][0]["result"].clone();
                assert_eq!(result, json!("stored"), "{kind}: {}", answer.json());
                if kind == "void_request" {
                    approve(kit).await;
                }
            }
        }
    }
}

/// The same day with the server away from the tablet, though it still counted the machines.
async fn offline(app: &Application, ana: &Signed, meters: &[(Machine, Uuid); 2], day: Vec<Step>) {
    let mut seq = 1_000;
    let mut records = vec![];
    for step in day {
        app.travel(5.minutes());
        match step {
            Step::Cycle(machine) => cycle(&meters[machine], now_ms()).await,
            Step::Record(kind, data) => {
                records.push(ana.record(seq, kind, now_ms(), data));
                seq += 1;
            }
        }
    }
    app.travel(8.hours());
    for part in records.chunks(50) {
        let results = outcomes(app, part).await;
        assert!(results.iter().all(|r| r == "stored"), "{results:?}");
    }
}

#[laravel::test]
async fn f013_sc006_a_day_reads_the_same_made_online_or_offline(app: Application) {
    let kit = kit().await;
    let meters = metered(&kit).await;
    let seed = 0x5eed_2026_1226;
    let mut with_server = day(&kit, &mut Dice(seed), 1);
    let mut without = day(&kit, &mut Dice(seed), 1_000);
    // The last count leaves both days with the same shelf.
    let count =
        json!({ "type": "count", "lines": [{ "item_id": kit.product.id, "counted": 100 }] });
    for day in [&mut with_server, &mut without] {
        day.insert(day.len() - 1, Step::Record("stock", count.clone()));
    }

    online(&app, &kit, &meters, with_server).await;
    let first = read(&kit, 1).await;
    app.travel(10.hours());
    let ana = sign_in(&app, "ana").await;
    offline(&app, &ana, &meters, without).await;
    approve(&kit).await;
    let mut second = read(&kit, 1_000).await;
    // The shelf before the first count of a day differs: 24 on the first, 100 on the second.
    assert_eq!(first.variances[0] - second.variances[0], 100 - 24);
    second.variances[0] = first.variances[0];
    assert_eq!(second, first);
    assert!(first.money[2] > 0, "a sale was voided");
    assert!(first.machines.iter().any(|m| m.1 > 0), "machines were sold");
}

/// A shop with one machine where any shifts may be open at once.
fn crowded(dice: &mut Dice) -> Inputs {
    let machine = MachineIn {
        id: uuid7(),
        name: "Washer 1".to_owned(),
        kind: MachineKind::Washer,
        active: true,
        validated: true,
    };
    let shifts: Vec<ShiftIn> = (0..5)
        .map(|_| {
            let opened_ms = dice.roll(1_000) * MINUTE;
            ShiftIn {
                id: uuid7(),
                opened_by: uuid7(),
                opened_ms,
                closed_ms: Some(opened_ms + (30 + dice.roll(240)) * MINUTE),
            }
        })
        .collect();
    let runs = (0..30)
        .map(|_| {
            let shift = &shifts[dice.roll(5) as usize];
            let length = shift.closed_ms.unwrap() - shift.opened_ms;
            RunIn {
                order_id: uuid7(),
                number: 1,
                owed: false,
                machine_id: machine.id,
                ts_ms: shift.opened_ms + dice.roll((length / MINUTE) as u64) * MINUTE,
                put_in_by: shift.opened_by,
                item_name: "Wash".to_owned(),
                state: SaleState::Recorded,
                approved_ms: None,
            }
        })
        .collect();
    let cycles = (0..30)
        .map(|_| {
            let started_ms = dice.roll(1_300) * MINUTE;
            CycleIn {
                machine_id: machine.id,
                channel_id: uuid7(),
                started_ms,
                ended_ms: Some(started_ms + 30 * MINUTE),
                status: CycleStatus::Complete,
                incomplete_reason: None,
                spans_gap: false,
                boundary_uncertain: false,
                profile_not_validated: false,
            }
        })
        .collect();
    Inputs {
        shifts,
        runs,
        cycles,
        machines: vec![machine],
        ..Inputs::default()
    }
}

/// The shifts reached from `id` by crossing times, found the slow way.
fn group(shifts: &[ShiftIn], id: Uuid) -> Vec<Uuid> {
    let mut found = vec![id];
    loop {
        let next = shifts.iter().find(|s| {
            !found.contains(&s.id)
                && shifts.iter().any(|o| {
                    found.contains(&o.id)
                        && o.opened_ms < s.closed_ms.unwrap()
                        && s.opened_ms < o.closed_ms.unwrap()
                })
        });
        match next {
            Some(shift) => found.push(shift.id),
            None => return found,
        }
    }
}

#[test]
fn f013_as6_7_shifts_open_at_once_are_checked_as_one() {
    let mut dice = Dice(0x5eed_2026_1227);
    let mut together = 0;
    for round in 0..200 {
        let inputs = crowded(&mut dice);
        let now = 2_000 * MINUTE;
        for shift in &inputs.shifts {
            let ids = group(&inputs.shifts, shift.id);
            let of = |id: Uuid| reconcile(&inputs, &Period::Shift(id), GRACE, now);
            let found = of(shift.id);
            let sold = inputs.runs.iter().filter(|r| {
                let mut shifts = inputs.shifts.iter().filter(|s| ids.contains(&s.id));
                shifts.any(|s| s.opened_ms <= r.ts_ms && s.closed_ms.is_none_or(|c| r.ts_ms < c))
            });
            assert_eq!(found.rows[0].sold, sold.count() as i64, "round {round}");
            let mut others = found.together.clone();
            others.sort();
            let mut expected: Vec<Uuid> =
                ids.iter().copied().filter(|&id| id != shift.id).collect();
            expected.sort();
            assert_eq!(others, expected, "round {round}");
            together += others.len();
            for other in others {
                assert_eq!(of(other).rows, found.rows, "round {round}");
            }
        }
        // Over all days nothing is counted twice, and nobody is pulled in.
        let days = Period::Days {
            from_ms: None,
            to_ms: None,
            attendant: None,
        };
        let all = reconcile(&inputs, &days, GRACE, now);
        assert_eq!((all.totals.sold, all.totals.counted), (30, 30));
        assert_eq!(all.together, Vec::<Uuid>::new());
    }
    assert!(together > 0, "some shifts crossed");
}

#[laravel::test]
async fn f013_as6_7_two_shifts_at_once_get_one_verdict_on_both_pages(app: Application) {
    let (kit, ana, ben, from) = f013_common::hour_of_two(&app, "ben").await;
    let meters = metered(&kit).await;
    let wash = |shift: i64, order: i64| {
        json!({ "shift": { "key": key(shift) }, "payment": "cash",
                "order_number": order,
                "lines": [{ "item_id": kit.pos.wash.id, "quantity": 2, "shown_minor": 6_000 }] })
    };
    // Two washes in each shift; the machine cannot tell whose were whose.
    for minute in [3, 8, 14, 17] {
        cycle(&meters[0], from + minute * MINUTE).await;
    }
    let one = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + 2 * MINUTE, wash(1, 1)),
        ana.record(3, "shift_close", from + 10 * MINUTE, counted(1, 62_000)),
    ];
    let other = [
        ben.record(101, "shift_open", from + 5 * MINUTE, opening()),
        ben.record(102, "sale", from + 6 * MINUTE, wash(101, 201)),
        ben.record(103, "shift_close", from + 20 * MINUTE, counted(101, 62_000)),
    ];
    assert_eq!(outcomes(&app, &one).await, ["stored"; 3]);
    let second = f013_common::outcomes_from(&app, f013_common::SECOND_TOKEN, &other).await;
    assert_eq!(second, ["stored"; 3]);

    for shift in [1, 101] {
        put_in_all(&kit, &shift_of(shift).await).await;
    }
    for (shift, name) in [(1, "ben"), (101, "ana")] {
        let shift = shift_of(shift).await;
        app.get(format!("/shifts/{}/reconciliation", shift.id))
            .acting_as(&kit.pos.owner)
            .await
            .assert_inertia()
            .equals("rows.0.machine.name", json!(kit.pos.washer.name))
            .equals("rows.0.sold", 4)
            .equals("rows.0.counted", 4)
            .equals("rows.0.verdict", "matches")
            .has_count("together", 1)
            .equals("together.0.attendant", name);
    }
}

/// The owner sells on the web until the closing of an hour ago arrives.
#[laravel::test]
async fn f013_as6_7_a_sale_made_after_closing_goes_by_its_time(app: Application) {
    let (kit, ana, from) = f013_common::hour(&app).await;
    let meters = metered(&kit).await;
    assert_eq!(
        outcomes(&app, &[ana.record(1, "shift_open", from, opening())]).await,
        ["stored"]
    );
    let shift = shift_of(1).await;
    let wash = async || {
        let line = NewLine {
            item_id: kit.pos.wash.id,
            quantity: 1,
            shown_minor: 6_000,
            parts: Vec::new(),
            asked: None,
            taken: Default::default(),
            add_ons: Vec::new(),
        };
        let sale = owner_sells_line(&kit, Some(&shift), line).await;
        put_in(&sale, kit.pos.washer.id, now_ms()).await;
        cycle(&meters[0], now_ms()).await;
    };
    // One in the shift, one inside the grace window after it, one past that window.
    wash().await;
    app.travel(5.minutes());
    let closed_ms = now_ms();
    app.travel(10.minutes());
    wash().await;
    app.travel(20.minutes());
    wash().await;
    app.travel(5.minutes());
    let close = ana.record(2, "shift_close", closed_ms, counted(1, 56_000));
    assert_eq!(outcomes(&app, &[close]).await, ["stored"]);

    let (shop, now) = (kit.pos.shop.id, now_ms());
    let sold = |rows: &[MachineRow]| rows.iter().map(|r| (r.sold, r.counted)).max();
    let alone = check(shop, Period::Shift(shift.id), now).await;
    assert_eq!(sold(&alone.rows), Some((2, 2)));
    let days = Period::Days {
        from_ms: Some(from - MINUTE),
        to_ms: None,
        attendant: None,
    };
    let day = check(shop, days, now).await;
    assert_eq!(sold(&day.rows), Some((2, 2)));
    assert_eq!(sold(&day.no_shift), Some((1, 1)));
}
