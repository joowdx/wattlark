//! 014 SC-009 over generated days: a shift is expected to hold its float and the cash taken in it,
//! and every sale is paid once or owed.

use crate::f014_common;

use app::actions::{Made, void_requests};
use app::models::{LaterPayment, Order, Shift, User};
use f014_common::*;
use laravel::testing::prelude::*;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

const STEPS: usize = 220;

struct Till {
    shift: Shift,
    /// What was counted when it closed.
    closed_with: Option<i64>,
    holds: i64,
}

struct Owes {
    order: Order,
    total: i64,
    /// The till its money lies in.
    paid: Option<(usize, LaterPayment)>,
    voided: bool,
}

struct Day<'a> {
    f: &'a Floor<'a>,
    tills: Vec<Till>,
    orders: Vec<Owes>,
}

impl Day<'_> {
    fn open_of(&self, user: &User) -> Option<usize> {
        let theirs = |t: &Till| t.closed_with.is_none() && t.shift.opened_by == user.id;
        self.tills.iter().position(theirs)
    }

    async fn step(&mut self, rng: &mut StdRng) {
        let f = self.f;
        let user = [&f.p.ana, &f.p.ben][rng.random_range(0..2)];
        let Some(till) = self.open_of(user) else {
            let shift = f.opens_offline(user).await;
            self.tills.push(Till {
                shift,
                closed_with: None,
                holds: 50_000,
            });
            return;
        };
        let any = |rng: &mut StdRng, all: &[Owes], fits: fn(&Owes) -> bool| {
            let fit: Vec<usize> = (0..all.len()).filter(|n| fits(&all[*n])).collect();
            (!fit.is_empty()).then(|| fit[rng.random_range(0..fit.len())])
        };
        match rng.random_range(0..10) {
            0 => {
                let till = &mut self.tills[till];
                till.shift = f.closes(user, &till.shift, till.holds).await;
                till.closed_with = Some(till.holds);
            }
            1..=4 => {
                let washes = rng.random_range(1..4);
                let shift = &self.tills[till].shift;
                let order = f.sold_later_by(user, shift, washes).await;
                self.orders.push(Owes {
                    order,
                    total: washes * 6_000,
                    paid: None,
                    voided: false,
                });
            }
            5..=7 => {
                let owed = |o: &Owes| o.paid.is_none() && !o.voided;
                let Some(n) = any(rng, &self.orders, owed) else {
                    return;
                };
                let shift = &self.tills[till].shift;
                let order = &mut self.orders[n];
                order.paid = Some((till, f.takes_cash(user, shift, &order.order).await));
                self.tills[till].holds += order.total;
            }
            8 => {
                let Some(n) = any(rng, &self.orders, |o| o.paid.is_some() && !o.voided) else {
                    return;
                };
                let (till, payment) = self.orders[n].paid.take().unwrap();
                f.undoes(&payment).await;
                self.tills[till].holds -= payment.amount_minor;
            }
            _ => {
                let Some(n) = any(rng, &self.orders, |o| !o.voided) else {
                    return;
                };
                let order = &mut self.orders[n];
                let sale = f.sale(&order.order).await;
                let made = Made::at(f.now());
                void_requests::request(&f.p.owner, &sale, "Wrong order", None, &made)
                    .await
                    .unwrap();
                f.wait(SEC);
                order.voided = true;
                if let Some((till, _)) = order.paid.take() {
                    self.tills[till].holds -= order.total;
                }
            }
        }
    }
}

#[laravel::test]
async fn f014_sc009_a_shift_holds_its_float_and_what_was_taken_in_it(app: Application) {
    let f = floor(&app).await;
    let rng = &mut StdRng::seed_from_u64(9);
    let mut day = Day {
        f: &f,
        tills: Vec::new(),
        orders: Vec::new(),
    };
    for _ in 0..STEPS {
        day.step(rng).await;
    }
    let mut adjusted = 0;
    for till in &day.tills {
        let page = f.shift_page(&till.shift).await;
        let expected = till.closed_with.unwrap_or(till.holds);
        let page = page.equals("shift.expected.minor", expected);
        if till
            .closed_with
            .is_some_and(|counted| counted != till.holds)
        {
            page.equals("shift.adjustment.expected_now.minor", till.holds);
            adjusted += 1;
        }
    }
    assert!(adjusted > 1, "only {adjusted} of {} tills", day.tills.len());

    let mut owed = 0;
    for order in &day.orders {
        let page = f.owner_opens(&format!("/orders/{}", order.order.id)).await;
        let payments = page.prop("sale.payments").unwrap().as_array().unwrap();
        let counting = payments.iter().filter(|p| p["state"] == "counted").count();
        if !order.voided {
            assert_eq!(counting, usize::from(order.paid.is_some()));
            page.equals("sale.owed", order.paid.is_none());
            owed += order.paid.as_ref().map_or(order.total, |_| 0);
        }
    }
    f.unpaid().await.equals("total.minor", owed);
    assert_history_agrees().await;
}
