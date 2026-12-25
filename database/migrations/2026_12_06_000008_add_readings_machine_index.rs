use laravel::db::AnyTransaction;

// Spec 008 R8: one machine's window without walking the shop's other meters.
const SQL: &str = "CREATE INDEX readings_machine_ts ON readings (machine_id, ts_ms);";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
