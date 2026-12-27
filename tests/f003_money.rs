//! 003 research R3: amounts are whole centavos, typed like `1240.50` and shown as `₱1,240.50`.
//! SC-002: every total the owner sees equals a hand count of the same sales, to the centavo.

use crate::f003_common;

use std::collections::BTreeMap;
use std::sync::Arc;

use app::models::{Sale, User};
use app::services::Clock;
use app::support::Money;
use app::support::fake::ManualClock;
use f003_common::shifts::at;
use f003_common::voids::*;
use f003_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

#[test]
fn parses_whole_and_two_decimal_amounts() {
    for (text, minor) in [
        ("0", 0),
        ("1240", 124_000),
        ("1240.5", 124_050),
        ("1240.50", 124_050),
        ("0.05", 5),
        ("60.00", 6_000),
    ] {
        assert_eq!(Money::parse(text), Some(Money(minor)), "input {text:?}");
    }
}

#[test]
fn refuses_signs_separators_symbols_and_extra_decimals() {
    for text in [
        "1,240",
        "-5",
        "+5",
        "1.234",
        "₱5",
        "",
        " 5 ",
        "5.",
        ".5",
        "1e3",
        "12a",
        "1 240",
        "99999999999999999999",
    ] {
        assert_eq!(Money::parse(text), None, "accepted {text:?}");
    }
}

#[test]
fn formats_with_the_currency_symbol_and_thousands() {
    assert_eq!(Money(124_050).format("PHP"), "₱1,240.50");
    assert_eq!(Money(0).format("PHP"), "₱0.00");
    assert_eq!(Money(5).format("PHP"), "₱0.05");
    assert_eq!(Money(6_000).format("PHP"), "₱60.00");
    assert_eq!(Money(123_456_789_012).format("PHP"), "₱1,234,567,890.12");
    assert_eq!(Money(-2_000).format("PHP"), "-₱20.00");
    assert_eq!(Money(150).format("USD"), "$1.50");
    assert_eq!(Money(150).format("SGD"), "SGD 1.50");
}

#[test]
fn checked_math_refuses_overflow() {
    assert_eq!(Money(6_000).checked_add(Money(1_500)), Some(Money(7_500)));
    assert_eq!(Money(6_000).checked_mul(3), Some(Money(18_000)));
    assert_eq!(Money(i64::MAX).checked_add(Money(1)), None);
    assert_eq!(Money(i64::MAX / 2 + 1).checked_mul(2), None);
}

#[test]
fn round_trips_through_its_plain_text() {
    assert_eq!(Money(124_050).to_string(), "1240.50");
    assert_eq!(Money::parse(&Money(5).to_string()), Some(Money(5)));
}

/// A fixed xorshift, so a failure replays the same day.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % sides
    }
}

/// What happens to a sale's void: none, left waiting, or decided before or after the close.
#[derive(Clone, Copy, PartialEq)]
enum Fate {
    Kept,
    Waiting,
    ApprovedOpen,
    RejectedOpen,
    ApprovedClosed,
    RejectedClosed,
}

const FATES: [Fate; 6] = [
    Fate::Kept,
    Fate::Waiting,
    Fate::ApprovedOpen,
    Fate::RejectedOpen,
    Fate::ApprovedClosed,
    Fate::RejectedClosed,
];

#[derive(Default)]
struct Hand {
    cash: i64,
    gcash: i64,
    voided: i64,
    expected: i64,
    counted: i64,
    adjustment: i64,
}

fn minor(v: i64) -> Value {
    json!(v)
}

#[laravel::test]
async fn f003_sc002_totals_equal_a_hand_count(app: Application) {
    let p = pos().await;
    let clock = ManualClock::new(at(&p, "2026-12-01T08:00"));
    app.swap_as(Arc::new(clock.clone()) as Arc<dyn Clock>);
    let minute = || clock.advance(60_000);
    let items = [&p.wash, &p.dry, &p.detergent];
    let mut dice = Dice(0x5eed_2026_1201);
    let mut hands: Vec<Hand> = Vec::new();
    let mut by_item: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    let mut dealt = [0; FATES.len()];

    for round in 0..4 {
        let user: &User = if round % 2 == 0 { &p.ana } else { &p.ben };
        let shift = open_shift(&app, user, &p).await;
        let mut hand = Hand {
            expected: shift.float_minor,
            ..Hand::default()
        };
        let mut sales: Vec<(Sale, Fate)> = Vec::new();
        for n in 0..7 {
            let first = dice.roll(3) as usize;
            let mut lines = vec![p.line(items[first], 1 + dice.roll(3) as i64).await];
            if dice.roll(2) == 0 {
                let second = (first + 1 + dice.roll(2) as usize) % 3;
                lines.push(p.line(items[second], 1 + dice.roll(3) as i64).await);
            }
            let reference = format!("GC2026{round}{n}");
            let gcash = (dice.roll(3) == 0).then_some(reference.as_str());
            let sale = sell(&app, user, &p, &shift, gcash, &lines).await;
            let roll = dice.roll(FATES.len() as u64) as usize;
            dealt[roll] += 1;
            let fate = FATES[roll];
            let amount: i64 = lines.iter().map(|l| l.quantity * l.shown_minor).sum();
            assert_eq!(sale.total_minor, amount);
            let voided = matches!(fate, Fate::ApprovedOpen | Fate::ApprovedClosed);
            if voided {
                hand.voided += amount;
            } else if gcash.is_some() {
                hand.gcash += amount;
            } else {
                hand.cash += amount;
            }
            if gcash.is_none() && fate != Fate::ApprovedOpen {
                hand.expected += amount;
            }
            if gcash.is_none() && fate == Fate::ApprovedClosed {
                hand.adjustment += amount;
            }
            if !voided {
                for line in &lines {
                    let name = &items.iter().find(|i| i.id == line.item).unwrap().name;
                    let entry = by_item.entry(name.clone()).or_default();
                    entry.0 += line.quantity;
                    entry.1 += line.quantity * line.shown_minor;
                }
            }
            if fate != Fate::Kept {
                phone::request_void(user, &sale, "wrong item")
                    .await
                    .unwrap();
            }
            sales.push((sale, fate));
            minute();
        }
        for (sale, fate) in &sales {
            let outcome = match fate {
                Fate::ApprovedOpen => "approve",
                Fate::RejectedOpen => "reject",
                _ => continue,
            };
            decide(&app, &p, &latest_request(sale).await, outcome, "checked").await;
        }
        minute();
        hand.counted = hand.expected + dice.roll(1_001) as i64 - 500;
        phone::close(user, &shift, hand.counted).await.unwrap();
        minute();
        for (sale, fate) in &sales {
            let outcome = match fate {
                Fate::ApprovedClosed => "approve",
                Fate::RejectedClosed => "reject",
                _ => continue,
            };
            decide(&app, &p, &latest_request(sale).await, outcome, "checked").await;
        }
        minute();
        hands.push(hand);
    }
    // The dice must have dealt every case at least once.
    assert!(dealt.iter().all(|&n| n > 0), "fates dealt: {dealt:?}");
    assert!(hands.iter().any(|h| h.adjustment > 0));
    assert!(hands.iter().any(|h| h.gcash > 0));

    let list = app
        .get(p.path("/shifts"))
        .acting_as(&p.owner)
        .await
        .assert_inertia();
    for (i, hand) in hands.iter().rev().enumerate() {
        let at = |field: &str| format!("shifts.{i}.{field}");
        list.equals(&at("cash.minor"), minor(hand.cash))
            .satisfies(&at("methods"), |m: Value| {
                taken_by(&m, "GCash") == hand.gcash
            })
            .equals(&at("voided.minor"), minor(hand.voided))
            .equals(&at("expected.minor"), minor(hand.expected))
            .equals(&at("counted.minor"), minor(hand.counted))
            .equals(&at("difference.minor"), minor(hand.counted - hand.expected));
        match hand.adjustment {
            0 => list.equals(&at("adjustment"), json!(null)),
            cash => list.equals(&at("adjustment.voided.minor"), cash),
        };
    }
    let sum = |f: fn(&Hand) -> i64| minor(hands.iter().map(f).sum());
    list.equals("totals.cash.minor", sum(|h| h.cash))
        .satisfies("totals.methods", |m: Value| {
            taken_by(&m, "GCash") == hands.iter().map(|h| h.gcash).sum::<i64>()
        })
        .equals("totals.voided.minor", sum(|h| h.voided))
        .equals("totals.expected.minor", sum(|h| h.expected))
        .equals("totals.counted.minor", sum(|h| h.counted));

    let totals = app
        .get(format!(
            "{}?from=2026-12-01&to=2026-12-01",
            p.path("/items")
        ))
        .acting_as(&p.owner)
        .await
        .assert_inertia();
    totals.has_count("rows", by_item.len());
    for (i, (name, (quantity, amount))) in by_item.iter().enumerate() {
        totals
            .equals(&format!("rows.{i}.name"), name.as_str())
            .equals(&format!("rows.{i}.quantity"), *quantity)
            .equals(&format!("rows.{i}.amount.minor"), *amount);
    }
    let total: i64 = by_item.values().map(|v| v.1).sum();
    totals.equals("total.minor", total);
}
