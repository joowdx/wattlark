//! 003 AS3-9: stored sales, prices, shifts and voids cannot be changed or deleted (research R4).

mod f003_common;

use app::models::{ItemPrice, Sale, VoidRequest};
use f003_common::ledger::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn f003_as3_9_stored_sales_cannot_be_changed_or_deleted(_app: Application) {
    let k = kit().await;
    for table in [
        "sales",
        "sale_lines",
        "item_prices",
        "void_requests",
        "void_decisions",
    ] {
        refused(&format!("UPDATE {table} SET shop_id = shop_id")).await;
        refused(&format!("DELETE FROM {table}")).await;
    }
    assert_eq!(
        Sale::find(k.sale.id).await.unwrap().unwrap().total_minor,
        3_000
    );
    assert_eq!(ItemPrice::query().count().await.unwrap(), 1);
}

#[laravel::test]
async fn f003_as3_9_a_shift_can_only_be_closed(_app: Application) {
    let k = kit().await;
    let id = k.shift.id;
    let owner = k.owner.id;
    refused(&format!(
        "UPDATE shifts SET float_minor = 500 WHERE id = '{id}'"
    ))
    .await;
    refused(&format!("DELETE FROM shifts WHERE id = '{id}'")).await;
    let close = format!(
        "UPDATE shifts SET closed_by = '{owner}', closed_ms = opened_ms + 1,
         closed_arrived_ms = opened_ms + 1, closed_certain = 1, counted_minor = 3000,
         expected_minor = 3000, gcash_minor = 0 WHERE id = '{id}'"
    );
    assert_eq!(run(&close).await, Ok(1));
    refused(&format!(
        "UPDATE shifts SET closed_by = NULL, closed_ms = NULL, closed_arrived_ms = NULL,
         closed_certain = NULL, counted_minor = NULL,
         expected_minor = NULL, gcash_minor = NULL WHERE id = '{id}'"
    ))
    .await;
    refused(&format!(
        "UPDATE shifts SET counted_minor = 1 WHERE id = '{id}'"
    ))
    .await;
    refused(&format!(
        "INSERT INTO sales (id, shop_id, shift_id, recorded_by, ts_ms, arrived_ms, payment,
                            total_minor, submit_key)
         VALUES ('{}', '{}', '{id}', '{owner}', 1, 1, 'cash', 100, 'abcdefghijklmnopqrstuvwxyz')",
        laravel::str::uuid7(),
        k.shift.shop_id
    ))
    .await;
}

#[laravel::test]
async fn f003_as3_9_a_sale_has_one_live_void(_app: Application) {
    let k = kit().await;
    let new_request = || {
        format!(
            "INSERT INTO void_requests (id, shop_id, sale_id, reason, requested_by, ts_ms,
                                        arrived_ms)
             VALUES ('{}', '{}', '{}', 'Wrong item', '{}', 1, 1)",
            laravel::str::uuid7(),
            k.sale.shop_id,
            k.sale.id,
            k.owner.id
        )
    };
    // The first request was rejected, so a new one is allowed; then it is pending.
    assert_eq!(run(&new_request()).await, Ok(1));
    refused(&new_request()).await;

    let pending: VoidRequest = VoidRequest::query()
        .filter(VoidRequest::id.ne(k.request.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    let approve = format!(
        "INSERT INTO void_decisions (id, shop_id, request_id, outcome, decided_by, ts_ms)
         VALUES ('{}', '{}', '{}', 'approve', '{}', 2)",
        laravel::str::uuid7(),
        k.sale.shop_id,
        pending.id,
        k.owner.id
    );
    assert_eq!(run(&approve).await, Ok(1));
    refused(&new_request()).await;
}
