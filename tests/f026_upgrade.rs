//! 026 FR-009: the upgrade keeps every row of a shop of 0.1.0, and its history stays sound.

mod f026_common;

use app::models::{AuditEntry, ChainStatus, ReceiptDetail, ReceivedEntry};
use app::services::sales_ledger;
use f026_common::old_shop;
use laravel::db::{self, sqlx::AssertSqlSafe};
use laravel::testing::prelude::*;

const KEPT: [&str; 5] = [
    "sales",
    "later_payments",
    "receipt_photos",
    "payment_method_versions",
    "audit_log",
];

/// Every row of `table`, as text.
async fn all(table: &str) -> Vec<(String,)> {
    let connection = db::default_connection().unwrap();
    let names: Vec<(String,)> = connection
        .query(AssertSqlSafe(format!(
            "SELECT name FROM pragma_table_info('{table}')"
        )))
        .select_as()
        .await
        .unwrap();
    let names: Vec<String> = names
        .into_iter()
        .map(|(n,)| format!("quote({n})"))
        .collect();
    let sql = format!(
        "SELECT {} FROM {table} ORDER BY rowid",
        names.join("||'|'||")
    );
    connection
        .query(AssertSqlSafe(sql))
        .select_as()
        .await
        .unwrap()
}

#[laravel::test(app = old_shop::on_its_own_file)]
async fn f026_as1_10_the_upgrade_changes_no_payment(app: Application) {
    old_shop::load().await;
    let mut before = Vec::new();
    for table in KEPT {
        before.push(all(table).await);
    }
    app.command("migrate --force").await.assert_successful();
    for (table, before) in KEPT.into_iter().zip(before) {
        assert!(!before.is_empty(), "{table}");
        assert_eq!(all(table).await, before, "{table}");
    }
    assert_eq!(ReceiptDetail::query().count().await.unwrap(), 0);
    assert_eq!(ReceivedEntry::query().count().await.unwrap(), 0);
    let chain = AuditEntry::verify_chain().await.unwrap();
    assert!(matches!(chain, ChainStatus::Intact { .. }), "{chain:?}");
    assert_eq!(sales_ledger::check().await.unwrap(), None);
}
