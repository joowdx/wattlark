//! 013 US6: a shift's figures when its records arrive late (research R12). What was stored at the
//! closing stays, and what came after it shows as an adjustment.

use crate::f013_common;

use app::actions::{Made, void_decisions, void_requests};
use app::models::{Outcome, Sale, Shift, StockEntry, StockType, VoidRequest};
use app::support::{now_ms, shop_time};
use f013_common::f010::Kit;
use f013_common::{
    MINUTE, SECOND_TOKEN, closing, counted, hour, hour_of_two, opening, outcomes, outcomes_from,
    owner_closes, owner_sells, sachets, shift_of, stock_in, void_of,
};
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::json;

async fn page(app: &Application, kit: &Kit, path: String) -> AssertablePage {
    app.get(path)
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
}

async fn shift_page(app: &Application, kit: &Kit, shift: &Shift) -> AssertablePage {
    page(app, kit, format!("/shifts/{}", shift.id)).await
}

async fn list_page(app: &Application, kit: &Kit) -> AssertablePage {
    page(app, kit, format!("/shops/{}/shifts", kit.pos.shop.id)).await
}

/// All of `records` must be stored.
async fn stored(app: &Application, records: &[serde_json::Value]) {
    let outcomes = outcomes(app, records).await;
    assert!(outcomes.iter().all(|o| o == "stored"), "{outcomes:?}");
}

#[laravel::test]
async fn f013_as6_1_a_late_record_shows_when_it_was_made_and_when_it_arrived(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    stored(
        &app,
        &[
            ana.record(1, "shift_open", from, opening()),
            ana.record(2, "sale", from + MINUTE, sachets(&kit, 1)),
            ana.record(3, "stock", from + 2 * MINUTE, stock_in(&kit)),
            ana.record(4, "void_request", from + 3 * MINUTE, void_of(2)),
            ana.record(5, "shift_close", from + 4 * MINUTE, closing(1)),
        ],
    )
    .await;
    let shift = shift_of(1).await;
    let sale = Sale::query().first_or_fail().await.unwrap();
    let request = VoidRequest::query().first_or_fail().await.unwrap();
    shift_page(&app, &kit, &shift)
        .await
        .equals("shift.opened_ms", from)
        .equals("shift.opened_arrived_ms", shift.opened_arrived_ms)
        .equals("shift.opened_certain", true)
        .equals("shift.closed_ms", from + 4 * MINUTE)
        .equals("shift.closed_arrived_ms", json!(shift.closed_arrived_ms))
        .equals("shift.closed_certain", true)
        .equals("sales.0.ts_ms", from + MINUTE)
        .equals("sales.0.arrived_ms", sale.arrived_ms)
        .equals("sales.0.late", true)
        .equals("sales.0.voids.0.requested_ms", from + 3 * MINUTE)
        .equals("sales.0.voids.0.arrived_ms", request.arrived_ms)
        .equals("sales.0.voids.0.time_certain", true);
    let entry = StockEntry::query()
        .filter(StockEntry::r#type.eq(StockType::StockIn))
        .first_or_fail()
        .await
        .unwrap();
    let path = format!("/items/{}/stock", kit.product.id);
    page(&app, &kit, path)
        .await
        .equals("entries.0.entry.id", json!(entry.id))
        .equals("entries.0.entry.ts_ms", from + 2 * MINUTE)
        .equals("entries.0.arrived_ms", entry.arrived_ms)
        .equals("entries.0.time_certain", true);
}

#[laravel::test]
async fn f013_as6_2_late_sales_of_a_closed_shift_are_an_adjustment(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    stored(
        &app,
        &[
            ana.record(1, "shift_open", from, opening()),
            ana.record(2, "sale", from + MINUTE, sachets(&kit, 1)),
        ],
    )
    .await;
    let shift = owner_closes(&kit, &shift_of(1).await, 59_000).await;
    assert_eq!(shift.expected_minor, Some(53_000));
    app.travel(5.minutes());
    stored(
        &app,
        &[
            ana.record(3, "sale", from + 2 * MINUTE, sachets(&kit, 1)),
            ana.record(4, "sale", from + 3 * MINUTE, sachets(&kit, 1)),
        ],
    )
    .await;
    let kept = Shift::find_or_fail(shift.id).await.unwrap();
    assert_eq!(format!("{kept:?}"), format!("{shift:?}"));
    shift_page(&app, &kit, &shift)
        .await
        .equals("shift.cash.minor", 9_000)
        .equals("shift.cash_at_closing.minor", 3_000)
        .equals("shift.methods_at_closing", json!([]))
        .equals("shift.expected.minor", 53_000)
        .equals("shift.difference.minor", 6_000)
        .equals("shift.adjustment.late_count", 2)
        .equals("shift.adjustment.late.minor", 6_000)
        .equals("shift.adjustment.voided_count", 0)
        .equals("shift.adjustment.expected_now.minor", 59_000)
        .equals("shift.adjustment.difference_now.minor", 0)
        .equals("shift.after_closing.count", 0)
        .has_count("sales", 3)
        .has_count("after_closing", 0);
}

#[laravel::test]
async fn f013_as6_2_a_void_and_a_late_sale_both_change_what_is_expected(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    stored(
        &app,
        &[
            ana.record(1, "shift_open", from, opening()),
            ana.record(2, "sale", from + MINUTE, sachets(&kit, 1)),
            ana.record(3, "sale", from + 2 * MINUTE, sachets(&kit, 1)),
            ana.record(4, "void_request", from + 3 * MINUTE, void_of(2)),
        ],
    )
    .await;
    let shift = owner_closes(&kit, &shift_of(1).await, 53_000).await;
    app.travel(5.minutes());
    let mut one = sachets(&kit, 1);
    one["lines"][0]["quantity"] = json!(1);
    stored(&app, &[ana.record(5, "sale", from + 4 * MINUTE, one)]).await;
    let request = VoidRequest::query().first_or_fail().await.unwrap();
    void_decisions::decide(&kit.pos.owner, &request, Outcome::Approve, None, now_ms())
        .await
        .unwrap();
    shift_page(&app, &kit, &shift)
        .await
        .equals("shift.expected.minor", 56_000)
        .equals("shift.adjustment.late_count", 1)
        .equals("shift.adjustment.late.minor", 1_500)
        .equals("shift.adjustment.voided_count", 1)
        .equals("shift.adjustment.voided.minor", 3_000)
        .equals("shift.adjustment.moved", json!(null))
        .equals("shift.adjustment.expected_now.minor", 54_500)
        .equals("shift.adjustment.difference_now.minor", -1_500);
}

/// The clock stands at 20:30 and the closing was made at 20:00.
#[laravel::test]
async fn f013_as6_5_an_owners_sale_after_a_late_closing_is_left_out(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    stored(&app, &[ana.record(1, "shift_open", from, opening())]).await;
    let shift = shift_of(1).await;
    let before = owner_sells(&kit, Some(&shift)).await;
    app.travel(10.minutes());
    let closed_ms = now_ms();
    app.travel(30.minutes());
    let after = owner_sells(&kit, Some(&shift)).await;
    app.travel(5.minutes());
    stored(
        &app,
        &[ana.record(2, "shift_close", closed_ms, counted(1, 51_500))],
    )
    .await;
    shift_page(&app, &kit, &shift)
        .await
        .equals("shift.closed_ms", closed_ms)
        .equals("shift.expected.minor", 51_500)
        .equals("shift.difference.minor", 0)
        .equals("shift.adjustment", json!(null))
        .equals("shift.after_closing.count", 1)
        .equals("shift.after_closing.cash.minor", 1_500)
        .has_count("sales", 1)
        .equals("sales.0.id", json!(before.id))
        .has_count("after_closing", 1)
        .equals("after_closing.0.id", json!(after.id));
    // The money is still in the shop's total.
    list_page(&app, &kit)
        .await
        .equals("shifts.0.cash.minor", 1_500)
        .equals("totals.cash.minor", 3_000)
        .has_count("no_shift", 0);
}

#[laravel::test]
async fn f013_a_shift_closed_on_the_web_while_its_tablet_sells(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    stored(&app, &[ana.record(1, "shift_open", from, opening())]).await;
    let shift = owner_closes(&kit, &shift_of(1).await, 50_000).await;
    let closed = shift.closed_ms.unwrap();
    app.travel(20.minutes());
    stored(
        &app,
        &[
            ana.record(2, "sale", closed - MINUTE, sachets(&kit, 1)),
            ana.record(3, "sale", closed + MINUTE, sachets(&kit, 1)),
            ana.record(4, "void_request", closed + 2 * MINUTE, void_of(3)),
        ],
    )
    .await;
    assert_eq!(
        outcomes(
            &app,
            &[ana.record(5, "shift_close", closed + 3 * MINUTE, closing(1))]
        )
        .await,
        ["shift_already_closed"]
    );
    shift_page(&app, &kit, &shift)
        .await
        .equals("shift.expected.minor", 50_000)
        .equals("shift.adjustment.late_count", 1)
        .equals("shift.adjustment.expected_now.minor", 53_000)
        .has_count("sales", 1)
        .has_count("after_closing", 1)
        .equals("after_closing.0.state", "void_pending")
        .equals("shift.pending_count", 1);
}

#[laravel::test]
async fn f013_an_owners_sale_with_no_shift_counts_in_the_late_shift_that_covers_it(
    app: Application,
) {
    let (kit, ana, from) = hour(&app).await;
    let sale = owner_sells(&kit, None).await;
    list_page(&app, &kit)
        .await
        .has_count("no_shift", 1)
        .equals("totals.cash.minor", 1_500);
    app.travel(20.minutes());
    let to = now_ms() - 10 * MINUTE;
    stored(
        &app,
        &[
            ana.record(1, "shift_open", from, opening()),
            ana.record(2, "sale", from + MINUTE, sachets(&kit, 1)),
            ana.record(3, "shift_close", to, counted(1, 54_500)),
        ],
    )
    .await;
    // The stored sale is not touched; where it counts is worked out.
    assert_eq!(Sale::find_or_fail(sale.id).await.unwrap().shift_id, None);
    shift_page(&app, &kit, &shift_of(1).await)
        .await
        .equals("shift.expected.minor", 54_500)
        .equals("shift.difference.minor", 0)
        .equals("shift.owner_cash.minor", 1_500)
        .has_count("sales", 2)
        .equals("sales.1.id", json!(sale.id));
    list_page(&app, &kit)
        .await
        .has_count("no_shift", 0)
        .equals("totals.cash.minor", 4_500);
    let shop = &kit.pos.shop;
    let day = &shop_time::local_text(sale.ts_ms, &shop.time_zone).unwrap()[..10];
    let path = format!("/shops/{}/counter/{day}", shop.id);
    page(&app, &kit, path).await.has_count("sales", 0);
}

/// Both opened offline: the owner's sale was put in the first tablet's shift while it looked open,
/// and belongs to the next one. The next one's closing came first.
#[laravel::test]
async fn f013_a_sale_that_moves_to_a_closed_shift_is_named_as_moved(app: Application) {
    let (kit, ana, ben, from) = hour_of_two(&app, "ben").await;
    stored(&app, &[ana.record(1, "shift_open", from, opening())]).await;
    let first = shift_of(1).await;
    app.travel(10.minutes());
    let closed_ms = now_ms();
    app.travel(20.minutes());
    owner_sells(&kit, Some(&first)).await;
    app.travel(10.minutes());
    let theirs = [
        ben.record(101, "shift_open", closed_ms + MINUTE, opening()),
        ben.record(102, "shift_close", now_ms(), counted(101, 51_500)),
    ];
    app.travel(5.minutes());
    let outcomes = outcomes_from(&app, SECOND_TOKEN, &theirs).await;
    assert_eq!(outcomes, ["stored", "stored"]);
    stored(
        &app,
        &[ana.record(2, "shift_close", closed_ms, counted(1, 50_000))],
    )
    .await;
    shift_page(&app, &kit, &first)
        .await
        .equals("shift.expected.minor", 50_000)
        .equals("shift.after_closing.count", 0);
    shift_page(&app, &kit, &shift_of(101).await)
        .await
        .equals("shift.expected.minor", 50_000)
        .equals("shift.adjustment.moved.minor", 1_500)
        .equals("shift.adjustment.difference_now.minor", 0);
}

/// 003 AS3-7 still holds: the void of a sale made and closed online is an adjustment of its own.
#[laravel::test]
async fn f013_a_void_approved_before_a_late_closing_is_no_adjustment(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    stored(
        &app,
        &[
            ana.record(1, "shift_open", from, opening()),
            ana.record(2, "sale", from + MINUTE, sachets(&kit, 1)),
        ],
    )
    .await;
    let closed_ms = now_ms();
    app.travel(5.minutes());
    let sale = Sale::query().first_or_fail().await.unwrap();
    let owner = &kit.pos.owner;
    void_requests::request(owner, &sale, "Wrong item", None, &Made::now())
        .await
        .unwrap();
    app.travel(5.minutes());
    stored(
        &app,
        &[ana.record(3, "shift_close", closed_ms, counted(1, 50_000))],
    )
    .await;
    shift_page(&app, &kit, &shift_of(1).await)
        .await
        .equals("shift.expected.minor", 50_000)
        .equals("shift.voided.minor", 3_000)
        .equals("shift.adjustment", json!(null));
}
