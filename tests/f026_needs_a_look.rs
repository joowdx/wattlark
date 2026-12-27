//! 026 US6: the payments that need a look, also those from before, and their count on the tab.

use crate::f026_common;

use app::models::Sale;
use app::services::payment_rows::{PaymentRow, PaymentRows, needs_a_look};
use f026_common::f014::f003::voids::{decide, latest_request, request_void};
use f026_common::f014::floor;
use f026_common::receipts::photographed;
use f026_common::{Paid, ids, old_shop};
use laravel::str::Uuid;
use laravel::testing::prelude::*;

const DAY: i64 = 24 * 60 * 60 * 1_000;

/// Those that need a look, by id; the count must say as many.
async fn look(shop: Uuid) -> Vec<PaymentRow> {
    let payments = PaymentRows::of(shop).await.unwrap();
    let query = payments
        .query()
        .filter(payments.counts())
        .filter(needs_a_look());
    let mut rows: Vec<PaymentRow> = query.get().await.unwrap();
    rows.sort_by_key(|r| r.id);
    let count = payments.to_check().await.unwrap();
    assert_eq!(usize::try_from(count).unwrap(), rows.len());
    rows
}

fn sorted<const N: usize>(mut ids: [Uuid; N]) -> [Uuid; N] {
    ids.sort();
    ids
}

#[laravel::test(app = old_shop::on_its_own_file)]
async fn f026_as6_10_old_payments_need_a_look_and_nothing_stored_is_changed(app: Application) {
    old_shop::upgraded(&app).await;
    let shop = old_shop::id("shop");
    let before = f026_common::rows(shop).await;
    let found = look(shop).await;
    let names = ["amount-differs", "capitals-large", "later-capitals-small"];
    assert_eq!(ids(&found), sorted(names.map(old_shop::id)));
    for row in &found {
        let amount = row.id == old_shop::id("amount-differs");
        assert_eq!(
            (row.amount_differs(), row.twin_id.is_some()),
            (amount, !amount)
        );
        assert!(!row.has_details);
    }
    let after = f026_common::rows(shop).await;
    assert_eq!(format!("{before:?}"), format!("{after:?}"));
}

#[laravel::test]
async fn f026_as6_8_a_tick_answers_it_and_taking_the_tick_away_asks_again(app: Application) {
    let floor = floor(&app).await;
    let shop = floor.p.shop.id;
    let shift = floor.opens(&floor.p.ana).await;
    let paid = photographed(&floor, &shift, "REF000001", Some(40_000)).await;
    assert_eq!(ids(&look(shop).await), [paid.id]);
    let now = floor.now();
    let row = Paid::from(&paid);
    row.ticked(&floor.p.owner, true, now).await;
    assert!(look(shop).await.is_empty());
    row.ticked(&floor.p.owner, false, now + 1).await;
    assert_eq!(ids(&look(shop).await), [paid.id]);
}

#[laravel::test]
async fn f026_as6_8_undone_or_voided_nothing_needs_a_look_for_it(app: Application) {
    let floor = floor(&app).await;
    let shop = floor.p.shop.id;
    let shift = floor.opens(&floor.p.ana).await;
    let mut twins = Vec::new();
    for number in ["REF000001", "REF000002"] {
        let paid = photographed(&floor, &shift, number, None).await;
        Paid::from(&paid).says("204615", Some("2026-12-26")).await;
        twins.push(paid);
    }
    let differs = photographed(&floor, &shift, "REF000003", Some(40_000)).await;
    let all = sorted([twins[0].id, twins[1].id, differs.id]);
    assert_eq!(ids(&look(shop).await), all);

    floor.undoes(&twins[1]).await;
    assert_eq!(ids(&look(shop).await), [differs.id]);

    let sale = Sale::find_or_fail(differs.sale_id).await.unwrap();
    request_void(&app, &floor.p.owner, &floor.p, &sale, "Wrong order").await;
    let request = latest_request(&sale).await;
    decide(&app, &floor.p, &request, "approve", "").await;
    assert!(look(shop).await.is_empty());
}

#[laravel::test]
async fn f026_as6_9_the_tab_counts_those_of_any_day_for_the_owner(app: Application) {
    let floor = floor(&app).await;
    let p = &floor.p;
    let shift = floor.opens(&p.ana).await;
    photographed(&floor, &shift, "REF000001", None).await;
    floor.unpaid().await.equals("paymentsToCheck", 0);
    photographed(&floor, &shift, "REF000002", Some(40_000)).await;
    floor.wait(40 * DAY);
    photographed(&floor, &shift, "REF000003", Some(1)).await;
    for page in [
        "shifts",
        "voids",
        "items",
        "stock",
        "reconciliations",
        "counter",
    ] {
        let page = floor.owner_opens(&p.path(&format!("/{page}"))).await;
        page.equals("paymentsToCheck", 2);
    }
    let refused = app.get(p.path("/shifts")).acting_as(&p.ana).await;
    refused.assert_status(403);
    refused.assert_dont_see("paymentsToCheck&quot;:2");
    refused.assert_dont_see("\"paymentsToCheck\":2");
}

#[laravel::test]
async fn f026_as6_9_two_reasons_count_once(app: Application) {
    let floor = floor(&app).await;
    let shift = floor.opens(&floor.p.ana).await;
    let first = photographed(&floor, &shift, "REF000001", Some(40_000)).await;
    let second = photographed(&floor, &shift, "REF000002", None).await;
    for paid in [&first, &second] {
        Paid::from(paid).says("204615", None).await;
    }
    let found = look(floor.p.shop.id).await;
    assert_eq!(ids(&found), sorted([first.id, second.id]));
    let both = found.iter().find(|r| r.id == first.id).unwrap();
    assert!(both.amount_differs());
    assert_eq!(both.twin_id, Some(second.id));
}
