//! 015 FR-011 and research R10: a closing keeps what each method took, under the name it had then.

use crate::f003_common;

use app::models::{Outcome, Shift, ShiftMethodTotal};
use f003_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Closes `shift` as the owner, who counted what was expected.
async fn close(app: &Application, p: &Pos, shift: &Shift) {
    app.post(format!("/shifts/{}/closing", shift.id))
        .acting_as(&p.owner)
        .from(&p.counter())
        .form([("counted", "500.00")])
        .await
        .assert_redirect_to(format!("/shifts/{}", shift.id));
}

async fn stored(shift: &Shift) -> Vec<ShiftMethodTotal> {
    let mut totals = ShiftMethodTotal::of_shifts([shift.id]).await.unwrap();
    totals.remove(&shift.id).unwrap_or_default()
}

#[laravel::test]
async fn f015_a_closing_stores_one_total_per_method_used(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let bpi = p.method("BPI").await;
    let maya = p.method("Maya").await;
    p.method("Unused").await;
    let one = [p.line(&p.detergent, 1).await];
    let mut sales = Vec::new();
    for (method, number) in [
        (Some(&bpi), Some("BPI0001")),
        (Some(&bpi), Some("BPI0002")),
        (Some(&p.gcash), Some("GCASH1")),
        (Some(&maya), Some("MAYA01")),
        (None, None),
    ] {
        let key = submit_key(&app, &p.owner, &p).await;
        let form = paid_form(&key, method.map(|m| m.id), number, &one);
        record(&app, &p.owner, &p, &shift, form).await;
        sales.push(last_sale().await);
    }
    void(&p, &sales[3], Some(Outcome::Approve)).await;
    close(&app, &p, &shift).await;

    let totals = stored(&shift).await;
    let told: Vec<_> = totals
        .iter()
        .map(|t| (t.method_id, t.name.as_str(), t.total_minor))
        .collect();
    assert_eq!(
        told,
        [
            (bpi.method_id, "BPI", 3_000),
            (p.gcash.method_id, "GCash", 1_500)
        ]
    );
    let mut methods = last_entry(shift.id).await.data_json()["methods"]
        .as_array()
        .unwrap()
        .clone();
    methods.sort_by_key(|m| m["name"].to_string());
    assert_eq!(
        methods,
        [
            json!({ "method_id": bpi.method_id, "name": "BPI", "total_minor": 3_000 }),
            json!({ "method_id": p.gcash.method_id, "name": "GCash", "total_minor": 1_500 }),
        ]
    );
}

/// A method renamed during the shift has one total, under its newest sale's name.
#[laravel::test]
async fn f015_a_renamed_method_has_one_total(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let bpi = p.method("BPI").await;
    let one = [p.line(&p.detergent, 1).await];
    let renamed = p.changed(&bpi, "BPI Savings", true).await;
    for (version, number) in [(&bpi, "BPI0001"), (&renamed, "BPI0002")] {
        let key = submit_key(&app, &p.owner, &p).await;
        let form = paid_form(&key, Some(version.id), Some(number), &one);
        record(&app, &p.owner, &p, &shift, form).await;
    }
    app.get(format!("/shifts/{}", shift.id))
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .satisfies("shift.methods", |m: Value| {
            m.as_array().unwrap().len() == 1 && taken_by(&m, "BPI Savings") == 3_000
        });
    close(&app, &p, &shift).await;
    let totals = stored(&shift).await;
    assert_eq!(totals.len(), 1);
    assert_eq!(totals[0].name, "BPI Savings");
    assert_eq!(totals[0].total_minor, 3_000);
}

#[laravel::test]
async fn f015_a_closing_with_only_cash_stores_no_method_total(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let one = [p.line(&p.detergent, 1).await];
    sell(&app, &p.owner, &p, &shift, None, &one).await;
    close(&app, &p, &shift).await;
    assert_eq!(count("shift_method_totals").await, 0);
    assert_eq!(last_entry(shift.id).await.data_json()["methods"], json!([]));
}
