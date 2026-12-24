//! The 011 fixture: the 010 shop, and the owner's sales sent as the Counter sends them, naming the
//! open shift the page showed or none.
#![allow(dead_code)]

#[path = "../f010_common/mod.rs"]
pub mod f010;

use app::models::{Sale, Shift};
use f010::f003::{Line, Pos, count, sale_form, submit_key};
use laravel::inertia::AssertablePage;
use laravel::str::Uuid;
use laravel::testing::prelude::*;

/// Posts the owner's sale and returns the Counter it lands on, errors and all.
pub async fn post_sale(
    app: &Application,
    p: &Pos,
    shown: Option<Uuid>,
    mut form: Vec<(String, String)>,
) -> AssertablePage {
    let shown = shown.map(|id| id.to_string()).unwrap_or_default();
    form.push(("shift_id".to_owned(), shown));
    app.post(p.path("/sales"))
        .acting_as(&p.owner)
        .from(&p.counter())
        .form(form)
        .follow_redirects()
        .await
        .assert_inertia()
}

/// The owner records a sale into `shift`, or with no shift, and it is stored.
pub async fn owner_sells(
    app: &Application,
    p: &Pos,
    shift: Option<&Shift>,
    reference: Option<&str>,
    lines: &[Line],
) -> Sale {
    let key = submit_key(app, &p.owner, p).await;
    let before = count("sales").await;
    let form = sale_form(&key, reference, lines);
    post_sale(app, p, shift.map(|s| s.id), form).await;
    assert_eq!(count("sales").await, before + 1);
    Sale::query()
        .filter(Sale::submit_key.eq(key))
        .first()
        .await
        .unwrap()
        .expect("the sale is stored")
}

/// Dry 50.00 and 3 × Detergent 15.00: ₱95.00.
pub async fn ninety_five(p: &Pos) -> Vec<Line> {
    vec![p.line(&p.dry, 1).await, p.line(&p.detergent, 3).await]
}
