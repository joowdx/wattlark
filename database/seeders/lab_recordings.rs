use std::path::Path;

use laravel::db::sqlx::sqlite::{SqliteConnectOptions, SqliteConnection};
use laravel::db::sqlx::{self, Connection};
use laravel::db::{self, seeder};
use laravel::model::create;

use crate::models::{
    Account, ApplianceProfile, Fitting, Machine, MachineKind, Meter, MeterChannel, Reading, Shop,
    Vendor,
};
use crate::services::cycles::journal;
use crate::support::tplink::DRIVER;

const LAB_DB: &str = "labs/data/wattlark.db";
const LAB_ACCOUNT: &str = "lab-recordings@wattlark.test";

/// Dummy data: each bench recording in the lab database becomes a disabled meter in the first
/// shop, fitted to a machine named after the recording, with its readings at their original times
/// and the cycles a replay of them finds.
#[seeder(without_events)]
pub async fn lab_recordings() -> laravel::Result<()> {
    let shop = Shop::query()
        .order_by(Shop::created_ms)
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("no shop yet: finish setup first"))?;
    import(Path::new(LAB_DB), &shop).await
}

struct Session {
    id: i64,
    label: String,
    started_at: i64,
}

/// Imports every session; does nothing when the lab account is already in the shop.
pub async fn import(lab_db: &Path, shop: &Shop) -> laravel::Result<()> {
    let imported = Account::query()
        .filter(Account::shop_id.eq(shop.id))
        .filter(Account::username.eq(LAB_ACCOUNT))
        .exists()
        .await?;
    if imported {
        return Ok(());
    }
    let mut lab = SqliteConnection::connect_with(
        &SqliteConnectOptions::new().filename(lab_db).read_only(true),
    )
    .await?;
    let sessions: Vec<(i64, String, i64)> =
        sqlx::query_as("SELECT id, label, started_at FROM sessions ORDER BY id")
            .fetch_all(&mut lab)
            .await?;

    let account = create!(Account {
        shop_id: shop.id,
        vendor: Vendor::Tplink,
        username: LAB_ACCOUNT,
        password_ct: vec![0u8; 32],
        password_nonce: vec![0u8; 24],
        password_set_ms: crate::support::now_ms(),
    })
    .await?;

    for (id, label, started_at) in sessions {
        let s = Session {
            id,
            label,
            started_at,
        };
        let meter = create!(Meter {
            shop_id: shop.id,
            mac: format!("02:4C:41:42:00:{:02X}", s.id),
            driver: DRIVER,
            account_id: Some(account.id),
            model: "P110M",
            enabled: false,
            created_ms: s.started_at,
        })
        .await?;
        let channel = create!(MeterChannel {
            shop_id: shop.id,
            meter_id: meter.id,
            number: 1,
        })
        .await?;
        let machine = match kind_of(&s.label) {
            Some(kind) => Some(fit(shop, &channel, &s, kind).await?),
            None => None,
        };
        let readings: Vec<(i64, f64, f64, f64, bool)> = sqlx::query_as(
            "SELECT ts_ms, power_w, voltage_v, current_a, is_on FROM readings
             WHERE session_id = ? ORDER BY ts_ms",
        )
        .bind(s.id)
        .fetch_all(&mut lab)
        .await?;
        let rows: Vec<Reading> = readings
            .into_iter()
            .map(|(ts_ms, power_w, voltage_v, current_a, relay_on)| Reading {
                channel_id: channel.id,
                ts_ms,
                shop_id: shop.id,
                machine_id: machine.as_ref().map(|m| m.id),
                power_w,
                voltage_v: Some(voltage_v),
                current_a: Some(current_a),
                relay_on: Some(relay_on),
            })
            .collect();
        for chunk in rows.chunks(1000) {
            db::query!(
                "INSERT INTO readings
                     (channel_id, ts_ms, shop_id, machine_id, power_w, voltage_v, current_a, relay_on)
                 VALUES {...chunk(channel_id, ts_ms, shop_id, machine_id, power_w, voltage_v,
                                  current_a, relay_on)}"
            )
            .insert()
            .await?;
        }
        if let Some(m) = &machine {
            journal::replay_machine(m, i64::MIN, i64::MAX).await?;
        }
    }
    Ok(())
}

/// The recording of the wrong machine stays on no machine.
fn kind_of(label: &str) -> Option<MachineKind> {
    if label.starts_with("Wrong machine") {
        None
    } else if label.starts_with("Dryer") {
        Some(MachineKind::Dryer)
    } else {
        Some(MachineKind::Washer)
    }
}

async fn fit(
    shop: &Shop,
    channel: &MeterChannel,
    s: &Session,
    kind: MachineKind,
) -> laravel::Result<Machine> {
    let machine = create!(Machine {
        shop_id: shop.id,
        name: format!("Lab {}: {}", s.id, s.label),
        kind,
        profile_id: match kind {
            MachineKind::Washer => ApplianceProfile::shipped_id("lg-front-loader", 2),
            MachineKind::Dryer => ApplianceProfile::shipped_id("bench-dryer", 1),
        },
    })
    .await?;
    create!(Fitting {
        shop_id: shop.id,
        machine_id: machine.id,
        channel_id: channel.id,
        from_ms: s.started_at,
    })
    .await?;
    Ok(machine)
}
