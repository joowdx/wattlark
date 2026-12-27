//! 014 FR-018: orders and their steps cannot be changed, removed or added past the app without the
//! history's check finding it.

use crate::f003_common;

use app::models::{AuditEntry, ChainStatus, Order, QueueEntry, Sale};
use app::services::AuditGate;
use f003_common::ledger::{audit_catalogue, run};
use f003_common::queue::{order_of, put_in, step_of};
use f003_common::{Pos, open_shift, pos, sell};
use laravel::str::{Uuid, uuid7};
use laravel::testing::prelude::*;

struct Kit {
    p: Pos,
    sale: Sale,
    order: Order,
    step: QueueEntry,
}

/// One wash sold and put in its washer.
async fn kit(app: &Application) -> Kit {
    let p = pos().await;
    audit_catalogue(&p.owner, &p.shop).await;
    let shift = open_shift(app, &p.ana, &p).await;
    let wash = [p.line(&p.wash, 1).await];
    let sale = sell(app, &p.ana, &p, &shift, None, &wash).await;
    put_in(&sale, p.washer.id, sale.ts_ms).await;
    let order = order_of(&sale).await;
    let step = QueueEntry::query().first_or_fail().await.unwrap();
    Kit {
        p,
        sale,
        order,
        step,
    }
}

async fn verdict() -> ChainStatus {
    AuditGate::new(true).verify().await.unwrap()
}

/// The verdict that names the history's entry about `row`.
async fn broken(row: Uuid) -> ChainStatus {
    let entry = AuditEntry::query().filter(AuditEntry::entity_id.eq(row));
    ChainStatus::Broken {
        first_bad_id: entry.first_or_fail().await.unwrap().id,
    }
}

#[laravel::test]
async fn f014_fr018_an_order_and_its_steps_agree_with_the_history(app: Application) {
    kit(&app).await;
    assert!(matches!(verdict().await, ChainStatus::Intact { .. }));
}

#[laravel::test]
async fn f014_fr018_a_changed_order_or_step_is_found(app: Application) {
    let k = kit(&app).await;
    run("DROP TRIGGER queue_entries_no_update").await.unwrap();
    let earlier = k.step.ts_ms - 1;
    let step = k.step.id;
    run(&format!(
        "UPDATE queue_entries SET ts_ms = {earlier} WHERE id = '{step}'"
    ))
    .await
    .unwrap();
    assert_eq!(verdict().await, broken(step).await);

    run("DROP TRIGGER orders_no_update").await.unwrap();
    let number = uuid7();
    run(&format!(
        "INSERT INTO order_numbers (id, shop_id, number, given_ms)
         VALUES ('{number}', '{}', 77, 1)",
        k.order.shop_id
    ))
    .await
    .unwrap();
    let order = k.order.id;
    run(&format!(
        "UPDATE orders SET number = 77, number_id = '{number}' WHERE id = '{order}'"
    ))
    .await
    .unwrap();
    assert_eq!(verdict().await, broken(order).await);
}

#[laravel::test]
async fn f014_fr018_a_removed_order_or_step_is_found(app: Application) {
    let k = kit(&app).await;
    run("DROP TRIGGER queue_entries_no_delete").await.unwrap();
    run("DELETE FROM queue_entries").await.unwrap();
    assert_eq!(verdict().await, broken(k.step.id).await);

    run("DROP TRIGGER orders_no_delete").await.unwrap();
    run("DELETE FROM orders").await.unwrap();
    assert_eq!(verdict().await, broken(k.order.id).await);
}

#[laravel::test]
async fn f014_fr018_an_order_removed_without_its_steps_is_found(app: Application) {
    let k = kit(&app).await;
    // A copy of the steps' table has no foreign key that would keep the order.
    for sql in [
        "DROP TRIGGER entry_things_of_a_mark",
        "DROP TRIGGER entry_things_of_the_order",
        "CREATE TABLE steps AS SELECT * FROM queue_entries",
        "DROP TABLE queue_entries",
        "ALTER TABLE steps RENAME TO queue_entries",
        "DROP TRIGGER orders_no_delete",
        "DELETE FROM orders",
    ] {
        run(sql).await.unwrap();
    }
    assert_eq!(verdict().await, broken(k.step.id).await);
}

#[laravel::test]
async fn f014_fr018_a_wash_sold_without_its_order_is_found(app: Application) {
    let p = pos().await;
    audit_catalogue(&p.owner, &p.shop).await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let detergent = [p.line(&p.detergent, 1).await];
    sell(&app, &p.ana, &p, &shift, None, &detergent).await;
    assert!(matches!(verdict().await, ChainStatus::Intact { .. }));

    let wash = [p.line(&p.wash, 1).await];
    let id = sell(&app, &p.ana, &p, &shift, None, &wash).await.id;
    for table in ["orders", "audit_log"] {
        run(&format!("DROP TRIGGER {table}_no_delete"))
            .await
            .unwrap();
    }
    run("DELETE FROM orders").await.unwrap();
    // The order's entry is the last one, so the chain still holds without it.
    run("DELETE FROM audit_log WHERE entity = 'order'")
        .await
        .unwrap();
    let entity = "sales";
    assert_eq!(verdict().await, ChainStatus::Unrecorded { entity, id });
}

#[laravel::test]
async fn f014_fr018_an_added_step_is_found(app: Application) {
    kit(&app).await;
    let id = uuid7();
    run(&format!(
        "INSERT INTO queue_entries (id, shop_id, order_id, step, user_id, ts_ms, arrived_ms,
                                    submit_key, position)
         SELECT '{id}', shop_id, order_id, 'packed', user_id, ts_ms, arrived_ms,
                'a-key-nobody-sent', 1 FROM queue_entries"
    ))
    .await
    .unwrap();
    let entity = "queue_entries";
    assert_eq!(verdict().await, ChainStatus::Unrecorded { entity, id });
}

#[laravel::test]
async fn f014_fr018_a_run_that_was_not_sold_is_found(app: Application) {
    let k = kit(&app).await;
    step_of(&k.sale, &k.order, &k.p.washer, 2, k.sale.ts_ms).await;
    let step = QueueEntry::query().filter(QueueEntry::run_no.eq(2));
    let step = step.first_or_fail().await.unwrap();
    assert_eq!(verdict().await, broken(step.id).await);
}
