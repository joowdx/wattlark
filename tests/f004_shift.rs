//! 004 User Story 1: sold against counted for one shift, per machine, with a verdict.

mod f003_common;
mod f004_common;

use app::models::{Outcome, Shift};
use f004_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Ana's shift from 08:00 to 14:00, with `fill` run while it is open.
async fn closed_shift(k: &Kit) -> Shift {
    k.shift(&k.p.ana, "08:00").await
}

async fn page(app: &Application, k: &Kit, shift: &Shift) -> laravel::inertia::AssertablePage {
    let page = k.page(app, &Kit::shift_url(shift)).await;
    page.component("Reconciliation/Index");
    page
}

#[laravel::test]
async fn f004_as1_1_three_sold_three_counted_matches(app: Application) {
    let k = kit(&app).await;
    let s = closed_shift(&k).await;
    for (sold, start, end) in [
        ("08:10", "08:20", "09:20"),
        ("09:30", "09:40", "10:40"),
        ("11:00", "11:05", "12:05"),
    ] {
        k.sell(&s, &k.washer1, 1, sold).await;
        k.cycle(&k.washer1, start, end).await;
    }
    let s = k.close(&s, "14:00").await;

    let w1 = row(&page(&app, &k, &s).await, "Washer 1");
    assert_eq!(
        (w1["sold"].clone(), w1["counted"].clone()),
        (json!(3), json!(3))
    );
    assert_eq!(w1["verdict"], "matches");
    assert_eq!(w1["verdict_label"], "Matches");
    assert_eq!(w1["causes_label"], Value::Null);
}

#[laravel::test]
async fn f004_as1_2_one_more_counted_is_a_possible_unpaid_run(app: Application) {
    let k = kit(&app).await;
    let s = closed_shift(&k).await;
    k.sell(&s, &k.washer2, 1, "08:10").await;
    k.sell(&s, &k.washer2, 1, "10:10").await;
    for (start, end) in [("08:20", "09:20"), ("10:20", "11:20"), ("12:00", "13:00")] {
        k.cycle(&k.washer2, start, end).await;
    }
    let s = k.close(&s, "14:00").await;

    let w2 = row(&page(&app, &k, &s).await, "Washer 2");
    assert_eq!(
        (w2["sold"].clone(), w2["counted"].clone()),
        (json!(2), json!(3))
    );
    assert_eq!(
        (w2["verdict"].clone(), w2["by"].clone()),
        (json!("more_counted"), json!(1))
    );
    assert_eq!(w2["verdict_label"], "1 more counted than sold");
    assert_eq!(w2["causes_label"], "a possible unpaid run");
}

#[laravel::test]
async fn f004_as1_3_one_more_sold_is_a_fault_a_walkout_or_a_mistake(app: Application) {
    let k = kit(&app).await;
    let s = closed_shift(&k).await;
    k.sell(&s, &k.dryer1, 1, "08:10").await;
    k.sell(&s, &k.dryer1, 1, "09:10").await;
    k.cycle(&k.dryer1, "08:20", "09:00").await;
    let s = k.close(&s, "14:00").await;

    let d1 = row(&page(&app, &k, &s).await, "Dryer 1");
    assert_eq!(
        (d1["sold"].clone(), d1["counted"].clone()),
        (json!(2), json!(1))
    );
    assert_eq!(
        (d1["verdict"].clone(), d1["by"].clone()),
        (json!("more_sold"), json!(1))
    );
    assert_eq!(d1["verdict_label"], "1 more sold than counted");
    assert_eq!(
        d1["causes_label"],
        "a machine fault, a customer who left, or a mistaken entry"
    );
}

#[laravel::test]
async fn f004_as1_4_wash_times_two_counts_two_sold(app: Application) {
    let k = kit(&app).await;
    let s = closed_shift(&k).await;
    k.sell(&s, &k.washer1, 2, "08:10").await;
    let s = k.close(&s, "14:00").await;

    assert_eq!(row(&page(&app, &k, &s).await, "Washer 1")["sold"], 2);
}

#[laravel::test]
async fn f004_as1_5_approved_void_is_left_out_and_reported(app: Application) {
    let k = kit(&app).await;
    let s = closed_shift(&k).await;
    let sale = k.sell(&s, &k.washer1, 2, "08:10").await;
    k.sell(&s, &k.washer1, 1, "09:10").await;
    k.void(&sale, Some((Outcome::Approve, "08:30")), "08:20")
        .await;
    let s = k.close(&s, "14:00").await;

    let w1 = row(&page(&app, &k, &s).await, "Washer 1");
    assert_eq!(
        (w1["sold"].clone(), w1["voided"].clone()),
        (json!(1), json!(2))
    );
    assert_eq!(w1["voided_after_close"], false);
}

#[laravel::test]
async fn f004_as1_6_pending_void_still_counts_and_is_marked(app: Application) {
    let k = kit(&app).await;
    let s = closed_shift(&k).await;
    let sale = k.sell(&s, &k.washer1, 1, "08:10").await;
    let rejected = k.sell(&s, &k.washer1, 1, "09:10").await;
    k.void(&sale, None, "08:20").await;
    k.void(&rejected, Some((Outcome::Reject, "09:30")), "09:20")
        .await;
    let s = k.close(&s, "14:00").await;

    let w1 = row(&page(&app, &k, &s).await, "Washer 1");
    assert_eq!(
        (w1["sold"].clone(), w1["pending"].clone()),
        (json!(2), json!(1))
    );
    assert_eq!(w1["voided"], 0);
}

#[laravel::test]
async fn f004_as1_7_the_shift_totals_sold_counted_and_mismatches(app: Application) {
    let k = kit(&app).await;
    let s = closed_shift(&k).await;
    k.sell(&s, &k.washer1, 1, "08:10").await;
    k.cycle(&k.washer1, "08:20", "09:20").await;
    k.cycle(&k.washer2, "08:20", "09:20").await;
    k.sell(&s, &k.dryer1, 2, "10:00").await;
    let s = k.close(&s, "14:00").await;

    let p = page(&app, &k, &s).await;
    let totals = p.prop("totals").cloned().expect("totals");
    assert_eq!(
        (totals["sold"].clone(), totals["counted"].clone()),
        (json!(3), json!(2))
    );
    assert_eq!(totals["by_verdict"]["matches"], 1);
    assert_eq!(totals["by_verdict"]["more_counted"], 1);
    assert_eq!(totals["by_verdict"]["more_sold"], 1);
    let names: Vec<_> = rows(&p)
        .iter()
        .map(|r| r["machine"]["name"].clone())
        .collect();
    assert_eq!(
        names,
        [json!("Dryer 1"), json!("Washer 2"), json!("Washer 1")]
    );
    assert_eq!(p.prop("open"), Some(&json!(false)));
}

#[laravel::test]
async fn f004_as1_8_an_attendant_is_refused(app: Application) {
    let k = kit(&app).await;
    let s = closed_shift(&k).await;
    let s = k.close(&s, "14:00").await;

    app.get(Kit::shift_url(&s))
        .acting_as(&k.p.ana)
        .await
        .assert_status(403);
}

#[laravel::test]
async fn a_cycle_ten_minutes_after_the_close_counts_in_grace_twenty_does_not(app: Application) {
    let k = kit(&app).await;
    let s = closed_shift(&k).await;
    let s = k.close(&s, "14:00").await;
    k.cycle(&k.washer1, "14:10", "15:10").await;
    k.cycle(&k.washer1, "14:20", "15:20").await;

    let w1 = row(&page(&app, &k, &s).await, "Washer 1");
    assert_eq!(
        (w1["counted"].clone(), w1["in_grace"].clone()),
        (json!(1), json!(1))
    );
}

#[laravel::test]
async fn a_cycle_that_ends_after_the_close_counts_in_the_shift(app: Application) {
    let k = kit(&app).await;
    let s = closed_shift(&k).await;
    k.sell(&s, &k.washer1, 1, "13:40").await;
    k.cycle(&k.washer1, "13:50", "14:50").await;
    let s = k.close(&s, "14:00").await;

    let w1 = row(&page(&app, &k, &s).await, "Washer 1");
    assert_eq!(
        (w1["counted"].clone(), w1["in_grace"].clone()),
        (json!(1), json!(0))
    );
    assert_eq!(w1["verdict"], "matches");
}

#[laravel::test]
async fn a_void_approved_after_the_close_is_left_out_and_noted(app: Application) {
    let k = kit(&app).await;
    let s = closed_shift(&k).await;
    let sale = k.sell(&s, &k.washer1, 1, "13:00").await;
    let s = k.close(&s, "14:00").await;
    k.void(&sale, Some((Outcome::Approve, "15:00")), "13:30")
        .await;

    let w1 = row(&page(&app, &k, &s).await, "Washer 1");
    assert_eq!(
        (w1["sold"].clone(), w1["voided"].clone()),
        (json!(0), json!(1))
    );
    assert_eq!(w1["voided_after_close"], true);
}

#[laravel::test]
async fn other_item_lines_are_not_counted(app: Application) {
    let k = kit(&app).await;
    let s = closed_shift(&k).await;
    k.sell_other(&s, "08:10").await;
    k.sell(&s, &k.washer1, 1, "08:20").await;
    let s = k.close(&s, "14:00").await;

    let p = page(&app, &k, &s).await;
    assert_eq!(p.prop("totals").unwrap()["sold"], 1);
}

#[laravel::test]
async fn a_machine_sold_with_no_cycle_and_no_gap_is_more_sold(app: Application) {
    let k = kit(&app).await;
    let s = closed_shift(&k).await;
    k.sell(&s, &k.washer2, 1, "08:10").await;
    let s = k.close(&s, "14:00").await;

    let w2 = row(&page(&app, &k, &s).await, "Washer 2");
    assert_eq!(
        (w2["verdict"].clone(), w2["by"].clone()),
        (json!("more_sold"), json!(1))
    );
    assert_eq!(w2["at_least"], false);
}

#[laravel::test]
async fn an_empty_shift_has_no_rows(app: Application) {
    let k = kit(&app).await;
    let s = closed_shift(&k).await;
    let s = k.close(&s, "14:00").await;

    assert!(rows(&page(&app, &k, &s).await).is_empty());
}

#[laravel::test]
async fn an_unknown_shift_is_not_found_and_another_shops_rows_stay_out(app: Application) {
    let k = kit(&app).await;
    app.get(format!("/shifts/{}/reconciliation", laravel::str::uuid7()))
        .acting_as(&k.p.owner)
        .await
        .assert_status(404);

    let s = closed_shift(&k).await;
    k.sell(&s, &k.washer1, 1, "08:10").await;
    let s = k.close(&s, "14:00").await;
    let theirs = open_shift(k.p.other_shop.id, &k.p.owner, k.at("08:00")).await;
    close_shift(&theirs, k.at("14:00")).await;

    let p = page(&app, &k, &s).await;
    let names: Vec<_> = rows(&p)
        .iter()
        .map(|r| r["machine"]["name"].clone())
        .collect();
    assert_eq!(names.len(), 3, "{names:?}");
}
