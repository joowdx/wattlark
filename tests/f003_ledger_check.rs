//! 003 SC-003: a change made past the triggers is caught by the ledger check (research R4a).

use crate::f003_common;

use app::models::{AuditEntry, ChainStatus};
use app::services::AuditGate;
use f003_common::ledger::*;
use laravel::testing::prelude::*;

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
         VALUES ('{id}', '{}', '{}', 2, '{}', 'Extra', 'service', 1, 1500, 1500)",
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
