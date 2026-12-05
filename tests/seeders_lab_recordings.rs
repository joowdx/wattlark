//! The lab recordings seeder: one disabled plug per bench session, readings kept at their times.

use app::models::{Assignment, Machine, MachineKind, Plug, Reading, Shop};
use app::seeders::import_lab_recordings;
use laravel::db::sqlx::sqlite::{SqliteConnectOptions, SqliteConnection};
use laravel::db::sqlx::{self, Connection};
use laravel::str::uuid7;
use laravel::testing::prelude::*;

async fn lab_db() -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("wattlark-lab-{}.db", uuid7()));
    let mut c = SqliteConnection::connect_with(
        &SqliteConnectOptions::new()
            .filename(&path)
            .create_if_missing(true),
    )
    .await
    .unwrap();
    for sql in [
        "CREATE TABLE sessions (id INTEGER PRIMARY KEY, label TEXT, started_at INTEGER)",
        "CREATE TABLE readings (session_id INTEGER, ts_ms INTEGER, power_w REAL, voltage_v REAL,
             current_a REAL, today_kwh REAL, month_kwh REAL, is_on INTEGER)",
        "INSERT INTO sessions VALUES (1, 'LG washing machine — warm cycle', 1000),
             (2, 'Wrong machine (not the LG washer) — standby only', 5000),
             (3, 'Dryer — high heat', 9000)",
        "INSERT INTO readings VALUES (1, 1000, 2.5, 230.1, 0.02, 0, 0, 1),
             (1, 2000, 1900.0, 229.0, 8.3, 0, 0, 1), (2, 5000, 0.4, 231.0, 0.0, 0, 0, 1),
             (3, 9000, 1700.0, 228.0, 7.4, 0, 0, 1)",
    ] {
        sqlx::query(sql).execute(&mut c).await.unwrap();
    }
    path
}

#[laravel::test]
async fn each_lab_session_becomes_a_disabled_plug_with_its_readings(_app: Application) {
    let shop = Shop::factory().create().await.unwrap();
    let lab = lab_db().await;
    import_lab_recordings(&lab, &shop).await.unwrap();
    import_lab_recordings(&lab, &shop).await.unwrap();
    let _ = std::fs::remove_file(&lab);

    let plugs = Plug::query().get().await.unwrap();
    assert_eq!(plugs.len(), 3);
    assert!(plugs.iter().all(|p| !p.enabled && p.shop_id == shop.id));

    let machines = Machine::query().get().await.unwrap();
    let kinds: Vec<_> = machines.iter().map(|m| (m.name.as_str(), m.kind)).collect();
    assert_eq!(kinds.len(), 2);
    assert!(kinds.contains(&(
        "Lab 1: LG washing machine — warm cycle",
        MachineKind::Washer
    )));
    assert!(kinds.contains(&("Lab 3: Dryer — high heat", MachineKind::Dryer)));
    assert_eq!(Assignment::query().get().await.unwrap().len(), 2);

    let washer_plug = plugs.iter().find(|p| p.mac.ends_with(":01")).unwrap();
    let washer = Reading::between(washer_plug.id, 0, 10_000).await.unwrap();
    assert_eq!(washer.len(), 2);
    assert_eq!(washer[1].power_w, 1900.0);
    assert!(washer[1].machine_id.is_some());

    let stray = plugs.iter().find(|p| p.mac.ends_with(":02")).unwrap();
    let stray = Reading::between(stray.id, 0, 10_000).await.unwrap();
    assert_eq!(stray.len(), 1);
    assert_eq!(stray[0].machine_id, None);
}
