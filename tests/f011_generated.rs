//! 011 SC-002 and SC-003 over generated sales: each shift's expected cash is its float plus the cash
//! sold into it, to the centavo, and every owner's sale is counted once wherever sales are counted.

mod f011_common;

use std::collections::HashMap;
use std::sync::Arc;

use app::actions::reconciliations::{MachineRow, Period, Reconciliation, reconcile};
use app::models::{Outcome, ReconciliationInputs, Sale, Shift, StockEntry};
use app::services::Clock;
use app::support::fake::ManualClock;
use f011_common::f010::f003::queue::put_in;
use f011_common::f010::f003::shifts::{at, set};
use f011_common::f010::f003::*;
use f011_common::f010::kit;
use f011_common::owner_sells;
use laravel::str::Uuid;
use laravel::testing::prelude::*;

/// A small repeatable generator.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (self.0 >> 33) % sides
    }
}

#[laravel::test]
async fn f011_sc002_every_shifts_expected_cash_adds_up(app: Application) {
    let p = pos().await;
    let items = [&p.wash, &p.dry, &p.detergent];
    let mut dice = Dice(0x5eed_2026_1224);
    let mut owner_sales = 0;
    for round in 0..4 {
        let user = if round % 2 == 0 { &p.ana } else { &p.ben };
        // Between shifts the owner's sale is in no drawer.
        let lines = [p.line(items[round % 3], 1).await];
        owner_sells(&app, &p, None, None, &lines).await;

        let shift = open_shift(&app, user, &p).await;
        let (mut cash, mut owner_cash) = (0, 0);
        for n in 0..8 {
            let item = items[dice.roll(3) as usize];
            let lines = [p.line(item, 1 + dice.roll(4) as i64).await];
            let reference = format!("GC2026{round}{n}");
            let gcash = (dice.roll(3) == 0).then_some(reference.as_str());
            let by_owner = dice.roll(2) == 0;
            let sale = if by_owner {
                owner_sales += 1;
                owner_sells(&app, &p, Some(&shift), gcash, &lines).await
            } else {
                sell(&app, user, &p, &shift, gcash, &lines).await
            };
            let voided = dice.roll(4) == 0;
            if voided {
                void(&p, &sale, Some(Outcome::Approve)).await;
            }
            if gcash.is_none() && !voided {
                cash += sale.total_minor;
                owner_cash += if by_owner { sale.total_minor } else { 0 };
            }
        }
        let expected = shift.float_minor + cash;
        let totals = Shift::totals(std::slice::from_ref(&shift)).await.unwrap();
        let totals = &totals[&shift.id];
        assert_eq!(
            (totals.expected_minor, totals.owner_cash_minor),
            (expected, owner_cash),
            "open, round {round}"
        );
        phone::close(user, &shift, expected).await.unwrap();
        let closed = Shift::find_or_fail(shift.id).await.unwrap();
        assert_eq!(
            closed.expected_minor,
            Some(expected),
            "closed, round {round}"
        );
    }
    assert!((1..32).contains(&owner_sales), "both kinds were dealt");
}

const MIN: i64 = 60_000;
const GRACE: i64 = 15 * MIN;

/// Sold and voided over `rows`.
fn units(rows: &[MachineRow]) -> (i64, i64) {
    (
        rows.iter().map(|r| r.sold).sum(),
        rows.iter().map(|r| r.voided).sum(),
    )
}

async fn check(shop: Uuid, period: Period, now: i64) -> Reconciliation {
    let inputs = ReconciliationInputs::load(shop, &period, GRACE, now)
        .await
        .unwrap();
    reconcile(&inputs, &period, GRACE, now)
}

/// The tallies here are kept as the sales are made: where a sale belongs is known from when the
/// test chose to make it, never asked of the code under test.
#[laravel::test]
async fn f011_sc003_every_owner_sale_is_counted_once(app: Application) {
    let k = kit().await;
    let p = &k.pos;
    let clock = ManualClock::new(at(p, "2026-12-01T06:00"));
    app.swap_as(Arc::new(clock.clone()) as Arc<dyn Clock>);
    let mut dice = Dice(0x5eed_2026_1225);
    let mut by_item: HashMap<Uuid, i64> = HashMap::new();
    // Sold and voided washes and dries, by the shift the machine check should count them in.
    let mut by_shift: HashMap<Option<Uuid>, (i64, i64)> = HashMap::new();
    let mut by_day: HashMap<&str, (i64, i64)> = HashMap::new();
    let mut shifts = Vec::new();
    let mut stock = 24;

    for (day, user) in [("2026-12-01", &p.ana), ("2026-12-02", &p.ben)] {
        set(p, &clock, &format!("{day}T06:00"));
        let mut open: Option<Shift> = None;
        let mut last: Option<Uuid> = None;
        // Before the shift, in it, inside the grace window after it, and past that window.
        for phase in 0..4 {
            match phase {
                1 => {
                    set(p, &clock, &format!("{day}T09:00"));
                    let shift = open_shift(&app, user, p).await;
                    last = Some(shift.id);
                    open = Some(shift);
                }
                2 => {
                    set(p, &clock, &format!("{day}T17:00"));
                    let shift = open.take().unwrap();
                    phone::close(user, &shift, 50_000).await.unwrap();
                    shifts.push(shift.id);
                }
                3 => set(p, &clock, &format!("{day}T17:16")),
                _ => {}
            }
            let owner_of = if matches!(phase, 1 | 2) { last } else { None };
            for _ in 0..3 {
                clock.advance(MIN * (1 + dice.roll(4) as i64));
                let item = [&p.wash, &p.dry, &k.product][dice.roll(3) as usize];
                let quantity = 1 + dice.roll(3) as i64;
                let lines = [p.line(item, quantity).await];
                let sale = owner_sells(&app, p, open.as_ref(), None, &lines).await;
                assert_eq!(sale.shift_id, open.as_ref().map(|s| s.id));
                for machine in [&p.washer, &p.dryer] {
                    put_in(&sale, machine.id, sale.ts_ms).await;
                }
                let voided = dice.roll(4) == 0;
                if voided {
                    app.post(format!("/sales/{}/void-requests", sale.id))
                        .acting_as(&p.owner)
                        .from(&p.counter())
                        .form([("reason", "wrong item")])
                        .await
                        .assert_redirect_to(p.counter());
                } else {
                    *by_item.entry(item.id).or_default() += quantity;
                }
                if item.id == k.product.id {
                    stock -= if voided { 0 } else { quantity };
                    continue;
                }
                let tallies = [
                    by_shift.entry(owner_of).or_default(),
                    by_day.entry(day).or_default(),
                ];
                for tally in tallies {
                    if voided {
                        tally.1 += quantity;
                    } else {
                        tally.0 += quantity;
                    }
                }
            }
        }
    }
    let now = clock.wall_ms();
    let shop = p.shop.id;

    let items: HashMap<Uuid, i64> = Sale::item_totals(shop, None, None)
        .await
        .unwrap()
        .as_sold
        .into_iter()
        .map(|t| (t.item_id, t.quantity))
        .collect();
    assert_eq!(items, by_item, "item totals");
    assert_eq!(
        StockEntry::on_hand(k.product.id).await.unwrap(),
        stock,
        "stock"
    );

    let owned: Vec<_> = shifts.iter().map(|id| by_shift.get(&Some(*id))).collect();
    assert!(
        owned.iter().all(Option::is_some) && by_shift.contains_key(&None),
        "every kind of place was dealt: {by_shift:?}"
    );
    for id in &shifts {
        let one = check(shop, Period::Shift(*id), now).await;
        assert_eq!(units(&one.rows), by_shift[&Some(*id)], "shift {id}");
        assert!(one.no_shift.is_empty());
    }
    let range = |from_ms, to_ms| Period::Days {
        from_ms,
        to_ms,
        attendant: None,
    };
    let all = check(shop, range(None, None), now).await;
    assert_eq!(units(&all.no_shift), by_shift[&None], "no shift");
    for (day, tally) in by_day {
        let from = at(p, &format!("{day}T00:00"));
        let one = check(shop, range(Some(from), Some(from + 24 * 60 * MIN)), now).await;
        let (rows, apart) = (units(&one.rows), units(&one.no_shift));
        assert_eq!((rows.0 + apart.0, rows.1 + apart.1), tally, "{day}");
    }
}
