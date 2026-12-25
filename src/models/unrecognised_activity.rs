use laravel::db;
use laravel::model::model;
use laravel::str::{self, Uuid};

use super::Witness;

/// Activity that was neither a cycle nor standby. Inserted once, when it ends.
#[model(table = "unrecognised_activity")]
pub struct UnrecognisedActivity {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub machine_id: Uuid,
    pub channel_id: Uuid,
    pub profile_id: Uuid,
    pub started_ms: i64,
    pub ended_ms: i64,
    pub energy_wh: f64,
    pub peak_w: f64,
    pub created_ms: i64,
}

impl UnrecognisedActivity {
    pub async fn record(
        w: Witness,
        started_ms: i64,
        ended_ms: i64,
        energy_wh: f64,
        peak_w: f64,
    ) -> laravel::Result<()> {
        let id = str::uuid7();
        let now = crate::support::now_ms();
        let (shop, machine, channel, profile) =
            (w.shop_id, w.machine_id, w.channel_id, w.profile_id);
        db::query!(
            "INSERT INTO unrecognised_activity (id, shop_id, machine_id, channel_id, profile_id,
                                                started_ms, ended_ms, energy_wh, peak_w, created_ms)
             VALUES ({id}, {shop}, {machine}, {channel}, {profile}, {started_ms}, {ended_ms},
                     {energy_wh}, {peak_w}, {now})
             ON CONFLICT (machine_id, started_ms) DO NOTHING"
        )
        .insert()
        .await?;
        Ok(())
    }

    pub async fn of_machine_between(
        machine_id: Uuid,
        from_ms: i64,
        to_ms: i64,
    ) -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::machine_id.eq(machine_id))
            .filter(Self::started_ms.ge(from_ms))
            .filter(Self::started_ms.lt(to_ms))
            .order_by(Self::started_ms)
            .get()
            .await
    }
}
