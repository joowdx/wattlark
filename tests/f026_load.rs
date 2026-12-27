//! 026 SC-007: 20,000 payments, 200 of them needing a look.

use crate::f026_common;

use std::time::{Duration, Instant};

use app::services::payment_rows::{PaymentRow, PaymentRows, needs_a_look, newest_first};
use app::services::payment_search::Number;
use f026_common::f014::f003::sql::accepted;
use f026_common::f014::{Floor, floor};
use f026_common::old_shop;
use laravel::testing::prelude::*;

const LIMIT: Duration = Duration::from_secs(2);
const LIMIT_OF_MORE: Duration = Duration::from_secs(1);

/// Numbered 1 to 20,000, a minute apart: every tenth in cash, every fifth paid later, all others
/// with a photo and its details. Ten in a thousand are doubtful, for five reasons; some of the
/// others are ticked, and 100 are voided.
async fn fill(floor: &Floor<'_>) {
    let (shop, owner) = (floor.p.shop.id, floor.p.owner.id);
    let gcash = floor.p.gcash.id;
    let start = floor.now() - 20_000 * 60_000;
    let numbers = "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 20000)";
    let id = |kind: u8| format!("printf('{kind:08x}-0000-7000-8000-%012x', i)");
    let (sale, later, detail, tick) = (id(1), id(2), id(3), id(4));
    let (request, decision) = (id(5), id(6));
    let key = "printf('made-up-submit-key-%d', i)";
    let photo = "a".repeat(64);
    // 501 and 503 of a thousand have one reference in two spellings, one of them paid later.
    let reference = "CASE i % 1000 WHEN 501 THEN printf('ref%09d', i + 2) \
                     ELSE printf('REF %09d', i) END";
    let read = "CASE WHEN i % 1000 IN (601, 602) THEN 999999 ELSE 10000 END";
    let by_method = |yes: &str| format!("CASE WHEN i % 10 = 0 THEN NULL ELSE {yes} END");
    let kind = "CASE WHEN i % 10 = 0 THEN 'cash' ELSE 'method' END";
    let paid = [
        format!("'{gcash}'"),
        reference.to_owned(),
        "'read'".to_owned(),
        format!("'{photo}'"),
        read.to_owned(),
    ]
    .map(|value| by_method(&value))
    .join(", ");
    let columns = "ts_ms, arrived_ms, submit_key, payment, payment_version_id, payment_ref,
                   ref_source, photo_sha256, amount_read_minor";
    let at = format!("{start} + i * 60000, {start} + i * 60000");
    accepted(&format!(
        "{numbers} INSERT INTO sales (id, shop_id, recorded_by, total_minor, {columns})
         SELECT {sale}, '{shop}', '{owner}', 10000, {at}, {key}, {kind}, {paid}
         FROM n WHERE i % 5 <> 3"
    ))
    .await;
    accepted(&format!(
        "{numbers} INSERT INTO sales
             (id, shop_id, recorded_by, total_minor, ts_ms, arrived_ms, submit_key, payment)
         SELECT {sale}, '{shop}', '{owner}', 10000, {at}, {key}, 'later' FROM n WHERE i % 5 = 3"
    ))
    .await;
    accepted(&format!(
        "{numbers} INSERT INTO later_payments (id, sale_id, shop_id, user_id, amount_minor, {columns})
         SELECT {later}, {sale}, '{shop}', '{owner}', 10000, {at}, {key}, {kind}, {paid}
         FROM n WHERE i % 5 = 3"
    ))
    .await;
    let payment = format!("CASE WHEN i % 5 = 3 THEN {later} END");
    let instapay = "printf('%06d', CASE i % 1000 WHEN 701 THEN i + 1 ELSE i END)";
    accepted(&format!(
        "{numbers} INSERT INTO receipt_details
             (id, shop_id, sale_id, payment_id, reference, instapay, instapay_key, read_day, state,
              account_fits, date_fits)
         SELECT {detail}, '{shop}', {sale}, {payment}, printf('REF%09d', i), '0004051' || {instapay},
                {instapay}, '2026-12-01',
                CASE WHEN i % 1000 IN (801, 802) THEN 'failed' ELSE 'complete' END,
                CASE WHEN i % 1000 IN (901, 902) THEN 0 ELSE 1 END, 1
         FROM n WHERE i % 10 <> 0"
    ))
    .await;
    accepted(&format!(
        "{numbers} INSERT INTO received_entries
             (id, shop_id, sale_id, payment_id, received, user_id, ts_ms)
         SELECT {tick}, '{shop}', {sale}, {payment}, 1, '{owner}', {start} + i * 60000
         FROM n WHERE i % 10 <> 0 AND i % 4 = 0 AND i % 1000 NOT BETWEEN 500 AND 999"
    ))
    .await;
    accepted(&format!(
        "{numbers} INSERT INTO void_requests (id, shop_id, sale_id, reason, requested_by, ts_ms, arrived_ms)
         SELECT {request}, '{shop}', {sale}, 'Wrong', '{owner}', {at} FROM n WHERE i % 200 = 7"
    ))
    .await;
    accepted(&format!(
        "{numbers} INSERT INTO void_decisions (id, shop_id, request_id, outcome, decided_by, ts_ms)
         SELECT {decision}, '{shop}', {request}, 'approve', '{owner}', {start} + i * 60000
         FROM n WHERE i % 200 = 7"
    ))
    .await;
}

/// What `asked` gives, and that it took less than `limit`.
async fn within<T>(
    what: &str,
    limit: Duration,
    asked: impl Future<Output = laravel::Result<T>>,
) -> T {
    let start = Instant::now();
    let given = asked.await.unwrap();
    let took = start.elapsed();
    println!("{what}: {took:?}");
    assert!(took < limit, "{what} took {took:?}");
    given
}

/// For quickstart steps 3 and M2: writes the made-up payments into a new database for a check
/// server, whose owner has the factory's name and password.
///
/// `WATTLARK_CHECK_DB=/…/wattlark.db cargo test --test f026_load -- --ignored`
#[laravel::test(app = old_shop::on_its_own_file)]
#[ignore = "makes the database of a check server"]
async fn f026_fill_a_check_server(app: Application) {
    let file = std::env::var("WATTLARK_CHECK_DB").expect("name the new database");
    app.command("migrate --force").await.assert_successful();
    fill(&floor(&app).await).await;
    // Refuses a file that is there already.
    accepted(&format!("VACUUM INTO '{file}'")).await;
}

#[laravel::test(app = old_shop::on_its_own_file)]
async fn f026_sc007_twenty_thousand_payments_are_shown_in_time(app: Application) {
    app.command("migrate --force").await.assert_successful();
    let floor = floor(&app).await;
    fill(&floor).await;
    let shop = floor.p.shop.id;

    let payments = within("what does not count", LIMIT, PaymentRows::of(shop)).await;
    let count = payments.query().count();
    assert_eq!(within("all counted", LIMIT, count).await, 20_000);

    let page = |cursor: Option<String>| {
        let page = newest_first(payments.query()).cursor_paginate::<PaymentRow>(50);
        async move { page.cursor(cursor).await }
    };
    let first = within("the first 50", LIMIT, page(None)).await;
    assert_eq!(first.items().len(), 50);
    let next = first.next_cursor();
    let more = within("the next 50", LIMIT_OF_MORE, page(next)).await;
    assert!(more.items()[0].ts_ms < first.items()[49].ts_ms);

    let number = Number::parse("ref-000012341").unwrap();
    let search = newest_first(payments.query().filter(number.found()));
    let found = within("a search", LIMIT, search.get::<PaymentRow>()).await;
    assert_eq!(found.len(), 1);

    let look = payments
        .query()
        .filter(payments.counts())
        .filter(needs_a_look());
    let look = newest_first(look).get::<PaymentRow>();
    let look = within("those that need a look", LIMIT, look).await;
    assert_eq!(look.len(), 200);
    let count = within("their count", LIMIT, payments.to_check()).await;
    assert_eq!(count, 200);
}
