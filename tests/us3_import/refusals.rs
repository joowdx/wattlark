//! The refusals of `wattlark:import` (contracts/cli.md): each one exits with its code, says why,
//! writes nothing to the app's database and leaves the source as it was.

use std::sync::Arc;

use app::models::User;
use app::services::storage::{FreeSpace, StorageMonitor};
use app::support::fake::FakeFreeSpace;
use app::support::instance_lock::InstanceLock;
use laravel::testing::prelude::*;
use serde_json::json;

use super::f001_api_common::exec;
use super::support::*;

#[laravel::test(app = super::support::app)]
async fn import_exits_2_while_the_old_server_holds_its_lock(app: Application) {
    let b = bench(&app);
    let _held = InstanceLock::acquire(&b.src.with_file_name("wattlark.lock")).unwrap();

    refused(
        &app,
        &b,
        2,
        "stop the old server first",
        "refused:lock_held",
    )
    .await;
}

#[laravel::test(app = super::support::app)]
async fn import_exits_4_when_the_database_already_holds_records(app: Application) {
    let b = bench(&app);
    let owner = User::factory().create().await.unwrap();

    let r = import(&app, &b).await;
    r.assert_exit_code(4)
        .assert_error_output_contains("target exists");
    b.assert_untouched();
    assert_eq!(super::f001_api_common::count("users").await, 1);
    assert_eq!(
        User::find(owner.id).await.unwrap().unwrap().username,
        owner.username
    );
    assert_eq!(b.report()["result"], "refused:target_exists");
}

#[laravel::test(app = super::support::app)]
async fn import_exits_5_without_twice_the_source_size_free(app: Application) {
    let b = bench(&app);
    let size = std::fs::metadata(&b.src).unwrap().len();
    let free = Arc::new(FakeFreeSpace::new(2 * size - 1));
    app.swap(StorageMonitor::new(free as Arc<dyn FreeSpace>));

    let report = refused(&app, &b, 5, "need 1 MB, 0 MB free", "refused:disk_space").await;
    assert_eq!(report["tables"], json!({}));
}

#[laravel::test(app = super::support::app)]
async fn import_exits_6_when_the_master_key_does_not_match(app: Application) {
    let b = bench(&app);
    std::fs::write(&b.key, [9u8; 32]).unwrap();

    let report = refused(
        &app,
        &b,
        6,
        "master key does not match",
        "refused:key_mismatch",
    )
    .await;
    assert_eq!(report["tables"], json!({}));
}

#[laravel::test(app = super::support::app)]
async fn import_exits_6_when_the_master_key_is_missing(app: Application) {
    let b = bench(&app);
    std::fs::remove_file(&b.key).unwrap();

    refused(&app, &b, 6, "master key", "refused:key_mismatch").await;
    assert!(!b.key.exists(), "a missing key is never made up");
}

/// A database that changes what it is given: the copy differs from the source, so the run
/// rolls back.
#[laravel::test(app = super::support::app)]
async fn import_exits_7_and_rolls_back_when_a_table_differs_after_copy(app: Application) {
    let b = bench(&app);
    exec(
        "CREATE TRIGGER rename_shops AFTER INSERT ON shops \
          BEGIN UPDATE shops SET name = 'Changed' WHERE id = NEW.id; END",
    )
    .await;

    let report = refused(
        &app,
        &b,
        7,
        "table shops: checksum differs",
        "refused:mismatch",
    )
    .await;
    let shops = &report["tables"]["shops"];
    assert_ne!(shops["sha256_source"], shops["sha256_target"]);
    let readings = &report["tables"]["readings"];
    assert_eq!(readings["sha256_source"], readings["sha256_target"]);
}

#[laravel::test(app = super::support::app)]
async fn import_exits_7_when_the_chain_breaks_after_copy(app: Application) {
    let b = bench(&app);
    exec("DROP TRIGGER audit_log_no_update").await;
    exec(
        "CREATE TRIGGER shift_seq_4 AFTER INSERT ON audit_log WHEN NEW.seq = 4 \
          BEGIN UPDATE audit_log SET ts_ms = ts_ms + 1 WHERE seq = 4; END",
    )
    .await;

    let report = refused(
        &app,
        &b,
        7,
        "audit chain breaks at seq 4",
        "refused:mismatch",
    )
    .await;
    let broken = json!({ "ok": false, "length": 5, "first_bad_seq": 4 });
    assert_eq!(report["chain_after"], broken);
}
