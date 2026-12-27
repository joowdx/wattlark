//! The lab recordings seeder: one disabled meter per bench session, readings kept at their times,
//! and the cycles a replay of them finds.

use crate::f002_cycles_common;

use app::models::{Cycle, Fitting, Machine, MachineKind, Meter, MeterChannel, Reading, Shop};
use app::seeders::import_lab_recordings;
use laravel::db::sqlx::sqlite::{SqliteConnectOptions, SqliteConnection};
use laravel::db::sqlx::{self, Connection};
use laravel::str::{Uuid, uuid7};
use laravel::testing::prelude::*;

const SCHEMA: [&str; 2] = [
    "CREATE TABLE sessions (id INTEGER PRIMARY KEY, label TEXT, started_at INTEGER)",
    "CREATE TABLE readings (session_id INTEGER, ts_ms INTEGER, power_w REAL, voltage_v REAL,
         current_a REAL, today_kwh REAL, month_kwh REAL, is_on INTEGER)",
];

async fn empty_lab_db() -> (std::path::PathBuf, SqliteConnection) {
    let path = std::env::temp_dir().join(format!("wattlark-lab-{}.db", uuid7()));
    let mut c = SqliteConnection::connect_with(
        &SqliteConnectOptions::new()
            .filename(&path)
            .create_if_missing(true),
    )
    .await
    .unwrap();
    for sql in SCHEMA {
        sqlx::query(sql).execute(&mut c).await.unwrap();
    }
    (path, c)
}

async fn lab_db() -> std::path::PathBuf {
    let (path, mut c) = empty_lab_db().await;
    for sql in [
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

/// The only channel of `meter`.
async fn channel(meter: &Meter) -> Uuid {
    MeterChannel::of(meter.id).await.unwrap()[0].id
}

#[laravel::test]
async fn each_lab_session_becomes_a_disabled_meter_with_its_readings(_app: Application) {
    let shop = Shop::factory().create().await.unwrap();
    let lab = lab_db().await;
    import_lab_recordings(&lab, &shop).await.unwrap();
    import_lab_recordings(&lab, &shop).await.unwrap();
    let _ = std::fs::remove_file(&lab);

    let meters = Meter::query().get().await.unwrap();
    assert_eq!(meters.len(), 3);
    assert!(meters.iter().all(|p| !p.enabled && p.shop_id == shop.id));

    let machines = Machine::query().get().await.unwrap();
    let kinds: Vec<_> = machines.iter().map(|m| (m.name.as_str(), m.kind)).collect();
    assert_eq!(kinds.len(), 2);
    assert!(kinds.contains(&(
        "Lab 1: LG washing machine — warm cycle",
        MachineKind::Washer
    )));
    assert!(kinds.contains(&("Lab 3: Dryer — high heat", MachineKind::Dryer)));
    assert_eq!(Fitting::query().get().await.unwrap().len(), 2);

    let washer_meter = meters.iter().find(|p| p.mac.ends_with(":01")).unwrap();
    let washer = Reading::between(channel(washer_meter).await, 0, 10_000)
        .await
        .unwrap();
    assert_eq!(washer.len(), 2);
    assert_eq!(washer[1].power_w, 1900.0);
    assert!(washer[1].machine_id.is_some());

    let stray = meters.iter().find(|p| p.mac.ends_with(":02")).unwrap();
    let stray = Reading::between(channel(stray).await, 0, 10_000)
        .await
        .unwrap();
    assert_eq!(stray.len(), 1);
    assert_eq!(stray[0].machine_id, None);
}

/// The bench fixtures as lab sessions, labelled the way the lab names them.
async fn bench_lab_db() -> std::path::PathBuf {
    let (path, mut c) = empty_lab_db().await;
    for (i, rec) in f002_cycles_common::recordings().iter().enumerate() {
        let label = match rec.profile.as_str() {
            "bench-dryer" => format!("Dryer — {}", rec.note),
            _ if rec.marks.is_empty() => "Wrong machine (not the LG washer) — standby only".into(),
            _ => format!("LG washing machine — {}", rec.note),
        };
        sqlx::query("INSERT INTO sessions VALUES (?, ?, ?)")
            .bind(i as i64 + 1)
            .bind(label)
            .bind(rec.samples[0].ts_ms)
            .execute(&mut c)
            .await
            .unwrap();
        for s in &rec.samples {
            sqlx::query("INSERT INTO readings VALUES (?, ?, ?, 230.0, 0.0, 0, 0, 1)")
                .bind(i as i64 + 1)
                .bind(s.ts_ms)
                .bind(s.power_w)
                .execute(&mut c)
                .await
                .unwrap();
        }
    }
    path
}

async fn cycles_of(kind: MachineKind) -> usize {
    let mut n = 0;
    for m in Machine::query().get().await.unwrap() {
        if m.kind == kind {
            n += Cycle::of_machine_between(m.id, i64::MIN, i64::MAX)
                .await
                .unwrap()
                .len();
        }
    }
    n
}

#[laravel::test]
async fn f002_lab_recordings_import_with_their_cycles(_app: Application) {
    let shop = Shop::factory().create().await.unwrap();
    let lab = bench_lab_db().await;
    import_lab_recordings(&lab, &shop).await.unwrap();
    assert_eq!(cycles_of(MachineKind::Washer).await, 15);
    assert_eq!(cycles_of(MachineKind::Dryer).await, 4);
    assert_eq!(Meter::query().count().await.unwrap(), 12);

    import_lab_recordings(&lab, &shop).await.unwrap();
    let _ = std::fs::remove_file(&lab);
    assert_eq!(cycles_of(MachineKind::Washer).await, 15);
    assert_eq!(cycles_of(MachineKind::Dryer).await, 4);
    assert_eq!(Cycle::query().count().await.unwrap(), 19);
}
