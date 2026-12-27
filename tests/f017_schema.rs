//! 017 data-model.md: what the database itself refuses about the answer for a running machine, the
//! records a tablet had sent before a rebuild, and the entries a rebuild writes.

use crate::f017_common;

use app::models::{Phone, QueueEntry};
use f017_common::f014::f003::ledger::refused;
use f017_common::f014::f003::sql::accepted;
use f017_common::*;
use laravel::str::Uuid;
use laravel::testing::prelude::*;

#[laravel::test]
async fn f017_schema_only_putting_in_and_moving_say_what_a_running_machine_does(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 0, None).await;
    f.marked(&order, &[put_in(wash(1), &f.washer2)]).await;
    let QueueEntry { id, .. } = entries(&order).await.remove(0);
    // A copy of the stored step with another key, `step`, `running` and `others`.
    let copy = |step: &str, running: &str, others: &str| {
        let machine = match step {
            "put_in" | "move" => "machine_id",
            _ => "NULL",
        };
        let key = laravel::str::random(32);
        let row = laravel::str::uuid7();
        format!(
            "INSERT INTO queue_entries (id, shop_id, order_id, step, run_kind, run_no, machine_id,
                 user_id, ts_ms, arrived_ms, submit_key, position, running,
                 others)
             SELECT '{row}', shop_id, order_id, '{step}', run_kind, run_no, {machine},
                 user_id, ts_ms, arrived_ms, '{key}', 1, {running}, {others}
             FROM queue_entries WHERE id = '{id}'"
        )
    };
    for step in ["put_in", "move"] {
        for running in ["NULL", "'in_it'", "'stopped'"] {
            for others in ["NULL", "'together'", "'taken_out'"] {
                accepted(&copy(step, running, others)).await;
            }
        }
        refused(&copy(step, "'maybe'", "NULL")).await;
        refused(&copy(step, "NULL", "'maybe'")).await;
    }
    accepted(&copy("take_out", "NULL", "NULL")).await;
    refused(&copy("take_out", "'stopped'", "NULL")).await;
    refused(&copy("still_in", "'in_it'", "NULL")).await;
    refused(&copy("take_out", "NULL", "'together'")).await;
}

#[laravel::test]
async fn f017_schema_a_tablet_has_sent_no_records_before_a_rebuild(app: Application) {
    let f = floor(&app).await;
    let phone = Phone::factory()
        .recycle(&f.p.shop)
        .recycle(&f.p.owner)
        .create()
        .await
        .unwrap();
    assert_eq!(phone.records_before, 0);
    accepted("UPDATE phones SET records_before = 12").await;
    let phone = Phone::find_or_fail(phone.id).await.unwrap();
    assert_eq!(phone.records_before, 12);
    refused("UPDATE phones SET records_before = -1").await;
    refused("UPDATE phones SET records_before = NULL").await;
}

#[laravel::test]
async fn f017_schema_the_key_of_an_earlier_record_stays(app: Application) {
    let f = floor(&app).await;
    let phone = Phone::factory()
        .recycle(&f.p.shop)
        .recycle(&f.p.owner)
        .create()
        .await
        .unwrap();
    let key = |phone: Uuid| {
        format!(
            "INSERT INTO earlier_records (phone_id, record_key) VALUES ('{phone}', 'record-key-1')"
        )
    };
    accepted(&key(phone.id)).await;
    refused(&key(phone.id)).await;
    refused(&key(laravel::str::uuid7())).await;
    refused("UPDATE earlier_records SET record_key = 'record-key-2'").await;
    refused("DELETE FROM earlier_records").await;
}

#[laravel::test]
async fn f017_schema_the_history_takes_what_a_rebuild_carried_over(app: Application) {
    let f = floor(&app).await;
    let entry = |action: &str| {
        let row = laravel::str::uuid7();
        format!(
            "INSERT INTO audit_log (id, ts_ms, shop_id, entity, entity_id, action, data, prev_hash,
                 hash)
             SELECT '{row}', 5, '{shop}', 'shop', '{shop}', '{action}', '{{}}', hash, randomblob(32)
             FROM audit_log ORDER BY rowid DESC LIMIT 1",
            shop = f.p.shop.id
        )
    };
    refused(&entry("carry")).await;
    accepted(&entry("carry_over")).await;
}
