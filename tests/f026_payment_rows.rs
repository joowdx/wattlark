//! 026 research R1, R3 and R7: every payment as one list, what does not count, and what needs a look.

use crate::f026_common;

use app::models::Order;
use app::services::money_taken::Left;
use app::services::payment_rows::{
    PaymentRow, PaymentRows, needs_a_look, newest_first, not_received,
};
use f026_common::f014::floor;
use f026_common::f014::money::by_reference;
use f026_common::{Paid, ids, old_shop, rows};
use laravel::db::{Builder, Raw, col};
use laravel::pagination::CursorPaginator;
use laravel::str::Uuid;
use laravel::testing::prelude::*;

async fn those(payments: &PaymentRows, condition: Raw) -> Vec<Uuid> {
    let query = payments.query().filter(payments.counts()).filter(condition);
    ids(&newest_first(query).get::<PaymentRow>().await.unwrap())
}

#[laravel::test(app = old_shop::on_its_own_file)]
async fn f026_as1_10_every_payment_of_the_old_shop_is_one_row(app: Application) {
    old_shop::upgraded(&app).await;
    let shop = old_shop::id("shop");
    let found = rows(shop).await;
    let mut expected = [
        "cash",
        "capitals-large",
        "read-erased",
        "voided",
        "amount-differs",
        "deleted-method",
        "later-cash",
        "later-undone",
        "later-corrected",
        "later-capitals-small",
        "later-two-first",
        "later-two-second",
    ]
    .map(old_shop::id);
    let mut listed = ids(&found);
    assert!(found.is_sorted_by_key(|r| std::cmp::Reverse((r.ts_ms, r.id))));
    listed.sort();
    expected.sort();
    assert_eq!(listed, expected);
    assert!(found.iter().all(|r| !r.received && !r.has_details));

    let corrected = found
        .iter()
        .find(|r| r.id == old_shop::id("later-corrected"));
    let corrected = corrected.unwrap();
    assert_eq!(corrected.sale_id, old_shop::id("sale-later-corrected"));
    assert_eq!(corrected.method_id, Some(old_shop::id("method-renamed")));
    assert_eq!(corrected.ref_read.as_deref(), Some("0045678901284"));

    let payments = PaymentRows::of(shop).await.unwrap();
    let left = |name| payments.left(old_shop::id(name));
    assert!(matches!(left("voided"), Some(Left::Voided(_))));
    assert!(matches!(left("later-undone"), Some(Left::Undone(_))));
    assert_eq!(left("later-two-second"), Some(Left::Double));
    assert_eq!(left("later-two-first"), None);
    let counting = payments.query().filter(payments.counts());
    assert_eq!(counting.count().await.unwrap(), 9);

    let mut look = those(&payments, needs_a_look()).await;
    let mut doubtful =
        ["amount-differs", "capitals-large", "later-capitals-small"].map(old_shop::id);
    look.sort();
    doubtful.sort();
    assert_eq!(look, doubtful);
    let twin = found
        .iter()
        .find(|r| r.id == old_shop::id("capitals-large"));
    assert_eq!(
        twin.unwrap().twin_id,
        Some(old_shop::id("later-capitals-small"))
    );
}

async fn page(query: &Builder, cursor: Option<String>) -> CursorPaginator<PaymentRow> {
    let page = newest_first(query.clone()).cursor_paginate::<PaymentRow>(4);
    page.cursor(cursor).await.unwrap()
}

#[laravel::test]
async fn f026_as1_11_pages_give_every_row_once_while_payments_arrive(app: Application) {
    let floor = floor(&app).await;
    let mut before = Vec::new();
    for _ in 0..5 {
        before.push(floor.sell(1, 0, None).await.sale_id);
    }
    let shift = floor.opens(&floor.p.ana).await;
    for n in 0..5 {
        let order = floor.sell_later(Some(&shift), 1, 0).await;
        let paid = by_reference(floor.p.gcash.id, &format!("REF00000{n}"));
        before.push(
            floor
                .takes(&floor.p.ana, &shift, &order, paid)
                .await
                .unwrap()
                .id,
        );
    }
    let payments = PaymentRows::of(floor.p.shop.id).await.unwrap();
    let query = payments.query();
    let first = page(&query, None).await;
    let mut seen = ids(first.items());

    let order = floor.sell_later(Some(&shift), 1, 0).await;
    floor.takes_cash(&floor.p.ana, &shift, &order).await;
    let old: Vec<PaymentRow> = rows(floor.p.shop.id).await;
    let row = old.iter().rfind(|r| r.later_payment_id.is_some()).unwrap();
    let paid = Paid {
        shop: row.shop_id,
        sale: row.sale_id,
        later: row.later_payment_id,
    };
    paid.ticked(&floor.p.owner, true, floor.now()).await;

    let mut next = first.next_cursor();
    while let Some(cursor) = next {
        let more = page(&query, Some(cursor)).await;
        seen.extend(ids(more.items()));
        next = more.next_cursor();
    }
    before.reverse();
    assert_eq!(seen, before);
}

#[laravel::test]
async fn f026_as3_2_the_latest_tick_counts(app: Application) {
    let floor = floor(&app).await;
    let order = floor.sell_later(None, 1, 0).await;
    let cash: Order = floor.sell(1, 0, None).await;
    let shift = floor.opens(&floor.p.ana).await;
    let paid = by_reference(floor.p.gcash.id, "REF000001");
    let payment = floor
        .takes(&floor.p.ana, &shift, &order, paid)
        .await
        .unwrap();
    let payments = PaymentRows::of(floor.p.shop.id).await.unwrap();
    let open = async || those(&payments, not_received()).await;
    assert_eq!(
        open().await,
        [payment.id],
        "cash {} is not compared",
        cash.sale_id
    );
    let paid = Paid::from(&payment);
    let now = floor.now();
    paid.ticked(&floor.p.owner, true, now).await;
    assert!(open().await.is_empty());
    paid.ticked(&floor.p.owner, false, now + 1).await;
    assert_eq!(open().await, [payment.id]);
    let row = payments.query().filter(col("id").eq(payment.id));
    let row = row.first::<PaymentRow>().await.unwrap().unwrap();
    assert_eq!((row.received, row.received_ms), (false, Some(now + 1)));
}
