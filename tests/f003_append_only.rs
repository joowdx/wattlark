//! 003 AS3-9 and SC-003: stored sales, prices, shifts and voids cannot be changed, and a change
//! made past the triggers is caught by the ledger check (research R4, R4a).

use app::models::{
    AuditAction, AuditEntity, AuditEntry, CatalogueItem, ChainStatus, ItemKind, ItemPrice,
    LineSpec, NewAuditEntry, Outcome, Sale, Shift, Shop, User, VoidDecision, VoidRequest,
};
use app::services::{AuditGate, sales_ledger};
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

struct Kit {
    owner: User,
    shift: Shift,
    sale: Sale,
    request: VoidRequest,
}

async fn record(
    owner: &User,
    shop: &Shop,
    entity: AuditEntity,
    id: laravel::str::Uuid,
    action: AuditAction,
    data: Value,
) {
    AuditEntry::append(NewAuditEntry {
        actor: Some(owner.id),
        shop: Some(shop.id),
        entity,
        entity_id: id,
        action,
        data,
    })
    .await
    .unwrap();
}

/// A shop with a priced item, an open shift and one sale, each with its audit entry; plus a
/// rejected void request on the sale.
async fn kit() -> Kit {
    let owner = User::factory().create().await.unwrap();
    let shop = Shop::factory().create().await.unwrap();
    let item = CatalogueItem::factory()
        .recycle(&shop)
        .priced(1_500, owner.id)
        .create()
        .await
        .unwrap();
    let price = item.current_price().await.unwrap().unwrap();
    let data = sales_ledger::price_data(&price);
    record(
        &owner,
        &shop,
        AuditEntity::Item,
        item.id,
        AuditAction::Create,
        data,
    )
    .await;

    let shift = Shift::factory()
        .recycle(&shop)
        .recycle(&owner)
        .create()
        .await
        .unwrap();
    let data = sales_ledger::shift_open_data(&shift);
    record(
        &owner,
        &shop,
        AuditEntity::Shift,
        shift.id,
        AuditAction::Open,
        data,
    )
    .await;

    let line = LineSpec {
        item_id: item.id,
        item_name: item.name.clone(),
        item_kind: ItemKind::Other,
        machine_id: None,
        quantity: 2,
        unit_price_minor: 1_500,
    };
    let sale = Sale::factory()
        .recycle(&shop)
        .recycle(&shift)
        .recycle(&owner)
        .lines(vec![line])
        .create()
        .await
        .unwrap();
    let data = sales_ledger::sale_data(&sale, &sale.lines().await.unwrap());
    record(
        &owner,
        &shop,
        AuditEntity::Sale,
        sale.id,
        AuditAction::Record,
        data,
    )
    .await;

    let now = app::support::now_ms();
    let request = create!(VoidRequest {
        shop_id: shop.id,
        sale_id: sale.id,
        reason: "Rang it twice",
        requested_by: owner.id,
        ts_ms: now,
    })
    .await
    .unwrap();
    let data = sales_ledger::void_request_data(&request);
    record(
        &owner,
        &shop,
        AuditEntity::Void,
        request.id,
        AuditAction::Request,
        data,
    )
    .await;
    let decision = create!(VoidDecision {
        shop_id: shop.id,
        request_id: request.id,
        outcome: Outcome::Reject,
        decided_by: owner.id,
        ts_ms: now,
    })
    .await
    .unwrap();
    let data = sales_ledger::void_decision_data(&decision);
    record(
        &owner,
        &shop,
        AuditEntity::Void,
        decision.id,
        AuditAction::Reject,
        data,
    )
    .await;

    let gate = AuditGate::new(true);
    assert!(matches!(
        gate.verify().await.unwrap(),
        ChainStatus::Intact { .. }
    ));
    Kit {
        owner,
        shift,
        sale,
        request,
    }
}

async fn run(sql: &str) -> Result<u64, String> {
    db::default_connection()
        .unwrap()
        .query(db::sqlx::AssertSqlSafe(sql.to_owned()))
        .update()
        .await
        .map_err(|e| e.to_string())
}

async fn refused(sql: &str) {
    assert!(run(sql).await.is_err(), "the database accepted: {sql}");
}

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
        "UPDATE shifts SET closed_by = '{owner}', closed_ms = opened_ms + 1, counted_minor = 3000,
         expected_minor = 3000, gcash_minor = 0 WHERE id = '{id}'"
    );
    assert_eq!(run(&close).await, Ok(1));
    refused(&format!(
        "UPDATE shifts SET closed_by = NULL, closed_ms = NULL, counted_minor = NULL,
         expected_minor = NULL, gcash_minor = NULL WHERE id = '{id}'"
    ))
    .await;
    refused(&format!(
        "UPDATE shifts SET counted_minor = 1 WHERE id = '{id}'"
    ))
    .await;
    refused(&format!(
        "INSERT INTO sales (id, shop_id, shift_id, recorded_by, ts_ms, payment, total_minor, submit_key)
         VALUES ('{}', '{}', '{id}', '{owner}', 1, 'cash', 100, 'abcdefghijklmnopqrstuvwxyz')",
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
            "INSERT INTO void_requests (id, shop_id, sale_id, reason, requested_by, ts_ms)
             VALUES ('{}', '{}', '{}', 'Wrong item', '{}', 1)",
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

#[laravel::test]
async fn f003_sc003_a_direct_edit_is_reported(_app: Application) {
    let k = kit().await;
    run("DROP TRIGGER sales_no_update").await.unwrap();
    run(&format!(
        "UPDATE sales SET total_minor = 100 WHERE id = '{}'",
        k.sale.id
    ))
    .await
    .unwrap();

    let gate = AuditGate::new(true);
    let entry = AuditEntry::query()
        .filter(AuditEntry::entity_id.eq(k.sale.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        gate.verify().await.unwrap(),
        ChainStatus::Broken {
            first_bad_id: entry.id
        }
    );
    assert!(!gate.ok());
}

#[laravel::test]
async fn f003_sc003_a_row_without_its_entry_is_reported(_app: Application) {
    let k = kit().await;
    let line = k.sale.lines().await.unwrap().remove(0);
    let id = laravel::str::uuid7();
    run(&format!(
        "INSERT INTO sale_lines (id, shop_id, sale_id, line_no, item_id, item_name, item_kind,
         quantity, unit_price_minor, line_total_minor)
         VALUES ('{id}', '{}', '{}', 2, '{}', 'Extra', 'other', 1, 1500, 1500)",
        line.shop_id, line.sale_id, line.item_id
    ))
    .await
    .unwrap();

    let gate = AuditGate::new(true);
    assert_eq!(
        gate.verify().await.unwrap(),
        ChainStatus::Unrecorded {
            entity: "sale_lines",
            id
        }
    );
    assert!(!gate.ok());
}
