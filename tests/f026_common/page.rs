//! The page Payments, as the owner gets it, and sales paid at once.

use app::actions::places::Place;
use app::actions::sale_payments::NewPayment;
use app::actions::{Made, sales};
use app::models::{Sale, Shift, User};
use laravel::inertia::AssertablePage;
use serde_json::Value;

use super::f014::{Floor, SEC};

/// The page with `query` in its address.
pub async fn payments(f: &Floor<'_>, query: &str) -> AssertablePage {
    f.owner_opens(&address(f, query)).await
}

pub fn address(f: &Floor<'_>, query: &str) -> String {
    f.p.path(&format!("/payments-taken?{query}"))
}

pub fn data(page: &AssertablePage) -> Vec<Value> {
    let payments = page.prop("payments.data").unwrap();
    payments.as_array().unwrap().clone()
}

pub fn shown(page: &AssertablePage) -> Vec<String> {
    let id = |p: &Value| p["id"].as_str().unwrap().to_owned();
    data(page).iter().map(id).collect()
}

/// Cash, then each method by name.
pub fn totals(page: &AssertablePage) -> (i64, Vec<(String, i64)>) {
    let totals = page.prop("totals").unwrap();
    let method = |m: &Value| {
        let name = m["name"].as_str().unwrap().to_owned();
        (name, m["total"]["minor"].as_i64().unwrap())
    };
    let methods = totals["methods"].as_array().unwrap().iter();
    let cash = totals["cash"]["minor"].as_i64().unwrap();
    (cash, methods.map(method).collect())
}

/// `user` sells `washes`, paid at once, in `shift` or, when it is the owner, with none open.
pub async fn sold(
    f: &Floor<'_>,
    user: &User,
    shift: Option<&Shift>,
    washes: i64,
    payment: NewPayment,
) -> Sale {
    let mut new = f.new_sale(washes, 0, None);
    new.payment = payment;
    let place = match shift {
        Some(shift) => Place::Shift(shift),
        None => Place::Shown {
            shop: f.p.shop.id,
            shift: None,
        },
    };
    let made = Made::at(f.now());
    let sale = sales::record(user, place, new, None, &made).await.unwrap();
    f.wait(SEC);
    sale
}
