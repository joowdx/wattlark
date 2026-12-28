use laravel::db::AnyTransaction;

// The networks that the owner added to the search for meters (022 FR-030). Empty in every shop from
// before this.
const COLUMN: &str = "ALTER TABLE shops ADD COLUMN meter_networks TEXT";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(COLUMN).unprepared().await?;
    Ok(())
}
