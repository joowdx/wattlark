//! 015 SC-007 over generated shifts: cash and the methods together are every sale that is not
//! voided, whatever was renamed, voided or sent late.

mod f013_common;

use std::collections::{HashMap, HashSet};

use app::actions::void_decisions;
use app::models::{
    Outcome, PaymentMethodVersion, Sale, SaleState, ShiftMethodTotal, VoidHistory, VoidRequest,
};
use app::services::shift_totals;
use app::support::now_ms;
use f013_common::f010::Kit;
use f013_common::{MINUTE, by_method, counted, hour, key, opening, outcomes, shift_of, void_of};
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

/// A small repeatable generator.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u64) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        ((self.0 >> 33) % sides) as usize
    }
}

fn sale(kit: &Kit, shift: i64, quantity: usize) -> Value {
    json!({
        "shift": { "key": key(shift) },
        "payment": "cash",
        "lines": [{ "item_id": kit.product.id, "quantity": quantity, "machine_id": null,
                    "shown_minor": 1_500 }],
    })
}

async fn approve_some(kit: &Kit, dice: &mut Dice) {
    for request in VoidRequest::query().get().await.unwrap() {
        if request.decision().await.unwrap().is_none() {
            let outcome = match dice.roll(3) {
                0 => Outcome::Reject,
                _ => Outcome::Approve,
            };
            void_decisions::decide(&kit.pos.owner, &request, outcome, None, now_ms())
                .await
                .unwrap();
        }
    }
}

/// Whether `sale` was voided when the closing was stored at `closed_ms`.
fn voids_before(voids: &HashMap<Uuid, VoidHistory>, sale: &Sale, closed_ms: i64) -> bool {
    let approved = voids.get(&sale.id).and_then(VoidHistory::approved_ms);
    approved.is_some_and(|ms| ms <= closed_ms)
}

#[laravel::test]
async fn f015_sc007_cash_and_methods_add_up_to_the_sales(app: Application) {
    let (kit, ana, start) = hour(&app).await;
    let mut dice = Dice(0x5eed_2026_1224);
    let mut methods: Vec<PaymentMethodVersion> = vec![kit.pos.gcash.clone()];
    for name in ["BPI", "Maya", "Card"] {
        methods.push(kit.pos.method(name).await);
    }
    let (mut seq, mut at) = (0, start);
    let (mut voided, mut renames, mut late_sales) = (0, 0, 0);
    for round in 0..12 {
        let mut next = |kind: &str, data: Value| {
            (seq, at) = (seq + 1, at + 1_000);
            ana.record(seq, kind, at, data)
        };
        let open = next("shift_open", opening());
        let first = open["seq"].as_i64().unwrap();
        assert_eq!(outcomes(&app, &[open]).await, ["stored"]);
        let mut late = vec![];
        for n in 0..14 {
            if dice.roll(5) == 0 {
                let which = dice.roll(4);
                let name = format!("Name {round} {n}");
                methods[which] = kit.pos.changed(&methods[which], &name, true).await;
                renames += 1;
            }
            let mut data = sale(&kit, first, 1 + dice.roll(4));
            // The fifth is cash.
            if let Some(method) = methods.get(dice.roll(5)) {
                by_method(&mut data, method, &format!("REF{round:03}{n:03}"));
            }
            let sale = next("sale", data);
            let void = (dice.roll(4) == 0)
                .then(|| next("void_request", void_of(sale["seq"].as_i64().unwrap())));
            let records = [Some(sale), void].into_iter().flatten().collect::<Vec<_>>();
            if dice.roll(4) == 0 {
                late_sales += 1;
                late.extend(records);
            } else {
                let sent = outcomes(&app, &records).await;
                assert!(sent.iter().all(|s| s == "stored"), "{sent:?}");
            }
        }
        approve_some(&kit, &mut dice).await;
        // Every second time the closing reaches the server before the late ones.
        let shift = shift_of(first).await;
        let close = next("shift_close", counted(first, 50_000));
        let sendings = match round % 2 {
            0 => [vec![close], late],
            _ => [late, vec![close]],
        };
        for records in sendings.iter().filter(|records| !records.is_empty()) {
            let sent = outcomes(&app, records).await;
            assert!(sent.iter().all(|s| s == "stored"), "{sent:?}");
        }
        app.travel(1.second());
        approve_some(&kit, &mut dice).await;

        let sales = Sale::query().filter(Sale::shift_id.eq(shift.id));
        let sales = sales.get().await.unwrap();
        assert_eq!(sales.len(), 14, "round {round}");
        let ids: Vec<Uuid> = sales.iter().map(|s| s.id).collect();
        let voids = VoidHistory::of(&ids).await.unwrap();
        let is_void = |s: &&Sale| {
            voids
                .get(&s.id)
                .is_some_and(|h| h.state() == SaleState::Voided)
        };
        let (gone, kept): (Vec<_>, Vec<_>) = sales.iter().partition(is_void);
        voided += gone.len();

        let shift = shift_of(first).await;
        let totals = shift_totals::of(std::slice::from_ref(&shift))
            .await
            .unwrap();
        let totals = &totals[&shift.id];
        let took = totals.methods.by_name();
        let by_method: i64 = took.iter().map(|t| t.total_minor).sum();
        let after = &totals.after_closing;
        assert_eq!(after.count, 0, "every sale was made in the shift");
        let sum: i64 = kept.iter().map(|s| s.total_minor).sum();
        assert_eq!(totals.cash_minor + by_method, sum, "round {round}");
        let ids: HashSet<_> = took.iter().map(|t| t.method_id).collect();
        assert_eq!(ids.len(), took.len(), "a renamed method has one total");
        assert!(took.iter().all(|t| t.total_minor > 0));

        // With no late record, the closing stored the same.
        if round % 2 == 1 {
            let stored = ShiftMethodTotal::of_shifts([shift.id]).await.unwrap();
            let stored = stored.get(&shift.id).map_or(&[][..], Vec::as_slice);
            let known: i64 = sales
                .iter()
                .filter(|s| !voids_before(&voids, s, shift.closed_arrived_ms.unwrap()))
                .map(|s| s.total_minor)
                .sum();
            let stored: i64 = stored.iter().map(|t| t.total_minor).sum();
            let cash = shift.expected_minor.unwrap() - shift.float_minor;
            assert_eq!(stored + cash, known, "round {round}");
        }
        at += MINUTE;
    }
    assert!(voided > 0 && renames > 0 && late_sales > 0);
}
