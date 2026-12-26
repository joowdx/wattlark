use laravel::db::AnyTransaction;

// A reference is found however it was spaced or capitalised (026 research R5): the expression is that
// of `support::reference::key_sql`.
const SQL: &str = r#"
DROP INDEX sales_shop_reference;
DROP INDEX later_payments_shop_reference;
CREATE INDEX sales_shop_reference_key
    ON sales (shop_id, upper(replace(replace(payment_ref, ' ', ''), '-', '')));
CREATE INDEX later_payments_shop_reference_key
    ON later_payments (shop_id, upper(replace(replace(payment_ref, ' ', ''), '-', '')));
"#;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}
