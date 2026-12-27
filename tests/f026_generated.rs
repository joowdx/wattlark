//! 026 SC-003 over generated days: cash and each method have the same total on the page Payments as
//! in their shift, on a day without one, and over a period.

use crate::f026_common;

use app::actions::sale_payments::NewPayment;
use app::actions::{Made, void_requests};
use app::models::{LaterPayment, Order, Sale, Shift};
use f026_common::f014::money::by_reference;
use f026_common::f014::{Floor, floor};
use f026_common::page::{payments, sold, totals};
use laravel::testing::prelude::*;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use serde_json::Value;

const STEPS: usize = 160;
const HOUR: i64 = 60 * 60 * 1_000;

#[derive(Default)]
struct Days {
    shifts: Vec<Shift>,
    open: Option<Shift>,
    owed: Vec<Order>,
    paid: Vec<LaterPayment>,
    sales: Vec<Sale>,
}

/// A figure of a page: cash, then each method that took something, by name.
fn figures(totals: &Value) -> (i64, Vec<(String, i64)>) {
    let methods = totals["methods"].as_array().unwrap().iter();
    let mut methods: Vec<(String, i64)> = methods
        .map(|m| {
            let name = m["name"].as_str().unwrap().to_owned();
            (name, m["total"]["minor"].as_i64().unwrap())
        })
        .filter(|(_, total)| *total != 0)
        .collect();
    methods.sort();
    (totals["cash"]["minor"].as_i64().unwrap(), methods)
}

async fn step(f: &Floor<'_>, all: &mut Days, rng: &mut StdRng, n: usize) {
    let bpi = rng.random_bool(0.5);
    let payment = match rng.random_range(0..3) {
        0 => NewPayment::Cash,
        _ if bpi => by_reference(all_bpi(f).await, &format!("BPI{n:05}")),
        _ => by_reference(f.p.gcash.id, &format!("GCASH{n:05}")),
    };
    let ana = &f.p.ana;
    let washes = rng.random_range(1..4);
    match (rng.random_range(0..12), all.open.clone()) {
        (0, None) => all.open = Some(f.opens(ana).await),
        (0, Some(shift)) => {
            let closed = f.closes(ana, &shift, 50_000).await;
            all.shifts.push(closed);
            all.open = None;
        }
        (1, _) => f.wait(5 * HOUR),
        (2..=4, open) => {
            let order = f.sell_later(open.as_ref(), washes, 0).await;
            all.owed.push(order);
        }
        (5 | 6, Some(shift)) if !all.owed.is_empty() => {
            let order = all.owed.remove(rng.random_range(0..all.owed.len()));
            all.paid.push(match rng.random_bool(0.3) {
                true => f.took_offline(ana, &shift, &order, f.now() - 1).await,
                false => f.takes(ana, &shift, &order, payment).await.unwrap(),
            });
        }
        (7, _) if !all.paid.is_empty() => {
            let paid = all.paid.remove(rng.random_range(0..all.paid.len()));
            f.undoes(&paid).await;
        }
        (8, _) if !all.sales.is_empty() => {
            let sale = all.sales.remove(rng.random_range(0..all.sales.len()));
            let made = Made::at(f.now());
            let void = void_requests::request(&f.p.owner, &sale, "Wrong order", None, &made);
            void.await.unwrap();
        }
        (_, Some(shift)) => {
            let sale = sold(f, ana, Some(&shift), washes, payment).await;
            all.sales.push(sale);
        }
        (_, None) => {
            let sale = sold(f, &f.p.owner, None, washes, payment).await;
            all.sales.push(sale);
        }
    }
}

/// The version of BPI, made the first time.
async fn all_bpi(f: &Floor<'_>) -> laravel::str::Uuid {
    use app::models::PaymentMethodVersion;
    let bpi = PaymentMethodVersion::query().filter(PaymentMethodVersion::name.eq("BPI"));
    match bpi.first().await.unwrap() {
        Some(bpi) => bpi.id,
        None => f.p.method("BPI").await.id,
    }
}

#[laravel::test]
async fn f026_sc003_the_totals_are_those_of_the_shift_the_day_and_the_period(app: Application) {
    let f = floor(&app).await;
    let rng = &mut StdRng::seed_from_u64(26);
    let mut all = Days::default();
    for n in 0..STEPS {
        step(&f, &mut all, rng, n).await;
    }
    all.shifts.extend(all.open.take());
    assert!(all.shifts.len() > 2, "{} shifts", all.shifts.len());

    for shift in &all.shifts {
        let page = f.shift_page(shift).await;
        let list = payments(&f, &format!("shift={}", shift.id)).await;
        assert_eq!(totals(&list), figures(page.prop("shift").unwrap()));
    }
    let shifts = f.owner_opens(&f.p.path("/shifts")).await;
    let list = payments(&f, "of=shifts").await;
    let period = figures(shifts.prop("totals").unwrap());
    assert_eq!(totals(&list), period);
    assert!(period.0 > 0 && period.1.len() == 2);

    let days = shifts.prop("no_shift").unwrap().as_array().unwrap();
    assert!(!days.is_empty());
    for day in days {
        let date = day["date"].as_str().unwrap();
        let owner = f.p.owner.id;
        let list = payments(&f, &format!("day={date}&owner={owner}")).await;
        let page = f.p.path(&format!("/counter/{date}?owner={owner}"));
        let page = f.owner_opens(&page).await;
        let cash = page.prop("cash.minor").unwrap().as_i64().unwrap();
        let methods = serde_json::json!({
            "cash": { "minor": cash }, "methods": page.prop("methods").unwrap(),
        });
        assert_eq!(totals(&list), figures(&methods), "{date}");
    }
}
