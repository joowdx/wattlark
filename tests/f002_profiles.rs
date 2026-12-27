//! Spec 002 US5: each machine is detected by its own appliance profile.

use crate::f001_api_common;
use crate::f002_cycles_common;

use std::collections::HashSet;
use std::path::PathBuf;

use app::models::{ApplianceProfile, AuditEntry, Cycle, Machine, MachineKind, SHIPPED};
use app::services::cycles::{Sample, journal};
use app::services::meter_driver::DriverError;
use app::support::fake::{Behaviour, FakeMeter, channel_of};
use f001_api_common::{Api, id};
use f002_cycles_common::{profile_file, recording, recordings, store, with_tail};
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn all_cycles(machine: Uuid) -> Vec<Cycle> {
    Cycle::of_machine_between(machine, i64::MIN, i64::MAX)
        .await
        .unwrap()
}

/// Plays samples through the fake meter one poll a second; a recording's hole is a stretch where
/// the meter does not answer.
async fn play(t: &Api, meter: &FakeMeter, samples: &[Sample]) {
    let (t0, end) = (samples[0].ts_ms, samples.last().unwrap().ts_ms);
    let mut i = 0;
    for at in (t0..=end).step_by(1000) {
        while i + 1 < samples.len() && samples[i + 1].ts_ms <= at {
            i += 1;
        }
        let in_hole = i + 1 < samples.len() && samples[i + 1].ts_ms - samples[i].ts_ms > 10_000;
        meter.set(|p| {
            p.power_w = samples[i].power_w;
            p.behaviour = if in_hole {
                Behaviour::Fail(DriverError::Unreachable("bench hole".into()))
            } else {
                Behaviour::Ok
            };
        });
        t.step().await;
    }
}

#[laravel::test]
async fn f002_us5_as1_new_machine_gets_chosen_or_general_profile(app: Application) {
    let t = Api::with_owner(&app).await;
    let shop = id(&t
        .post("/api/shops", json!({ "name": "Main", "time_zone": "UTC" }))
        .await);
    let lg = ApplianceProfile::shipped_id("lg-front-loader", 1);
    let url = format!("/api/shops/{shop}/machines");

    let r = t
        .post(
            &url,
            json!({ "name": "W1", "kind": "washer", "profile_id": lg }),
        )
        .await;
    r.assert_status(201);
    assert_eq!(r.json()["profile_id"], json!(lg));
    let stored = Machine::find(id(&r)).await.unwrap().unwrap();
    assert_eq!(stored.profile_id, lg);

    let r = t
        .post(&url, json!({ "name": "W2", "kind": "washer" }))
        .await;
    r.assert_status(201);
    let general = ApplianceProfile::latest_general(MachineKind::Washer)
        .await
        .unwrap();
    assert_eq!(general.key, "general-washer");
    assert_eq!(r.json()["profile_id"], json!(general.id));

    let dryer = ApplianceProfile::shipped_id("bench-dryer", 1);
    let r = t
        .post(
            &url,
            json!({ "name": "W3", "kind": "washer", "profile_id": dryer }),
        )
        .await;
    r.assert_status(400);
    assert_eq!(r.json()["error"], "invalid");
    assert!(r.json()["fields"]["profile_id"].is_string(), "{}", r.json());
}

#[laravel::test]
async fn f002_us5_as2_general_profile_marks_cycles_not_validated(_app: Application) {
    let m = store::metered(MachineKind::Washer, "general-washer").await;
    let rec = recording("rec-01.csv");
    m.record(&with_tail(&rec.params(), &rec.samples)).await;

    journal::replay_machine(&m.machine, i64::MIN, i64::MAX)
        .await
        .unwrap();
    let cycles = all_cycles(m.machine.id).await;
    assert!(!cycles.is_empty());
    assert!(cycles.iter().all(|c| c.profile_not_validated), "{cycles:?}");
}

#[laravel::test]
async fn f002_us5_as3_profile_change_applies_to_later_cycles_only(app: Application) {
    let t = Api::with_owner(&app).await;
    let f = t.register_meter().await;
    let general = ApplianceProfile::latest_general(MachineKind::Washer)
        .await
        .unwrap();
    let lg = ApplianceProfile::shipped_id("lg-front-loader", 1);
    let rec = recording("rec-01.csv");
    let samples = with_tail(&rec.params(), &rec.samples);
    let half = samples.len() / 2;

    play(&t, &f.meter, &samples[..half]).await;
    let r = t
        .patch(
            &format!("/api/machines/{}", f.machine),
            json!({ "profile_id": lg }),
        )
        .await;
    r.assert_ok();
    assert_eq!(r.json()["profile_id"], json!(lg));
    play(&t, &f.meter, &samples[half..]).await;
    play(&t, &f.meter, &samples).await;

    let cycles = all_cycles(f.machine).await;
    assert_eq!(cycles.len(), 2, "{cycles:?}");
    assert_eq!(cycles[0].profile_id, general.id);
    assert!(cycles[0].profile_not_validated);
    assert_eq!(cycles[1].profile_id, lg);
    assert!(!cycles[1].profile_not_validated);

    let audits = AuditEntry::query()
        .filter(AuditEntry::entity.eq("profile".to_owned()))
        .get()
        .await
        .unwrap();
    assert_eq!(audits.len(), 1, "{audits:?}");
    let data: Value = serde_json::from_str(&audits[0].data).unwrap();
    assert_eq!(data["machine_id"], json!(f.machine));
    assert_eq!(data["from"], json!(general.id));
    assert_eq!(data["to"], json!(lg));
}

#[laravel::test]
async fn f002_us5_a_washer_set_up_by_mistake_becomes_a_dryer_and_counts_its_runs(app: Application) {
    let t = Api::with_owner(&app).await;
    let f = t.register_meter().await;
    let url = format!("/api/machines/{}", f.machine);
    let washer_profile = ApplianceProfile::shipped_id("lg-front-loader", 1);

    let r = t
        .patch(
            &url,
            json!({ "kind": "dryer", "profile_id": washer_profile }),
        )
        .await;
    r.assert_status(400);
    assert!(r.json()["fields"]["profile_id"].is_string(), "{}", r.json());

    let r = t.patch(&url, json!({ "kind": "dryer" })).await;
    r.assert_ok();
    let general_dryer = ApplianceProfile::latest_general(MachineKind::Dryer)
        .await
        .unwrap();
    assert_eq!(r.json()["kind"], "dryer");
    assert_eq!(r.json()["profile_id"], json!(general_dryer.id));

    let rec = common_dryer();
    play(&t, &f.meter, &with_tail(&rec.params(), &rec.samples)).await;
    let cycles = all_cycles(f.machine).await;
    assert_eq!(cycles.len(), rec.marks.len(), "{cycles:?}");
    assert!(cycles.iter().all(|c| c.profile_id == general_dryer.id));

    let audits = AuditEntry::query()
        .filter(AuditEntry::entity.eq("profile".to_owned()))
        .get()
        .await
        .unwrap();
    assert_eq!(audits.len(), 1, "{audits:?}");
    let data: Value = serde_json::from_str(&audits[0].data).unwrap();
    assert_eq!(data["kind"], json!({ "from": "washer", "to": "dryer" }));
}

#[laravel::test]
async fn f002_us5_a_dryer_changed_mid_run_counts_that_run_from_its_start(app: Application) {
    let t = Api::with_owner(&app).await;
    let f = t.register_meter().await;
    let rec = common_dryer();
    let samples = with_tail(&rec.params(), &rec.samples);
    let first = &rec.marks[0];
    let mid = samples
        .iter()
        .position(|s| s.ts_ms >= (first.start_ms + first.end_ms) / 2)
        .unwrap();

    play(&t, &f.meter, &samples[..mid]).await;
    assert!(all_cycles(f.machine).await.is_empty());
    t.patch(
        &format!("/api/machines/{}", f.machine),
        json!({ "kind": "dryer" }),
    )
    .await
    .assert_ok();
    play(&t, &f.meter, &samples[mid..]).await;

    let cycles = all_cycles(f.machine).await;
    assert_eq!(cycles.len(), rec.marks.len(), "{cycles:?}");
    // From its start, not from the change: the whole run's length.
    let length = cycles[0].ended_ms.unwrap() - cycles[0].started_ms;
    assert!(
        (length - (first.end_ms - first.start_ms)).abs() <= 2 * first.tolerance_ms,
        "{length} vs {}",
        first.end_ms - first.start_ms
    );
}

#[laravel::test]
async fn f002_us5_a_run_stored_without_its_cycle_opens_on_restart(_app: Application) {
    // A dryer run read under washer rules before a restart: the stored rows miss it.
    let m = store::metered(MachineKind::Dryer, "general-dryer").await;
    let rec = common_dryer();
    let first = &rec.marks[0];
    let mid = (first.start_ms + first.end_ms) / 2;
    let before: Vec<Sample> = rec
        .samples
        .iter()
        .copied()
        .filter(|s| s.ts_ms < mid)
        .collect();
    m.record(&before).await;

    let (_, starts) = journal::resume(m.machine.id, channel_of(m.meter.id, 1), mid)
        .await
        .unwrap();
    let open = Cycle::open_of_machine(m.machine.id)
        .await
        .unwrap()
        .expect("the run is open");
    assert_eq!(starts, vec![open.started_ms]);
    assert!(
        (open.started_ms - first.start_ms).abs() <= first.tolerance_ms,
        "{open:?}"
    );
}

fn common_dryer() -> f002_cycles_common::Recording {
    f002_cycles_common::dryers().remove(0)
}

#[laravel::test]
async fn f002_us5_as4_validated_profiles_are_backed_by_the_replay_suite(_app: Application) {
    let recs = recordings();
    let replayed: HashSet<&str> = recs.iter().map(|r| r.profile.as_str()).collect();
    let mut shipped = HashSet::new();
    for json in SHIPPED {
        let file = app::models::ProfileFile::parse(json).unwrap();
        if file.validated {
            assert!(
                replayed.contains(file.key.as_str()),
                "{} is validated but no recording replays it",
                file.key
            );
        }
        shipped.insert(file.key);
    }
    for r in &recs {
        assert!(
            shipped.contains(&r.profile),
            "{}: unknown profile {}",
            r.file,
            r.profile
        );
    }

    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cycles");
    let listed: HashSet<&str> = recs.iter().map(|r| r.file.as_str()).collect();
    for entry in std::fs::read_dir(dir).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        if name.ends_with(".csv") {
            assert!(listed.contains(name.as_str()), "{name} has no marks");
        }
    }

    // A shipped version is never edited in place: changed numbers need a new version.
    let edited = SHIPPED[0].replace("\"spin_min_ms\": 20000", "\"spin_min_ms\": 25000");
    assert_ne!(edited, SHIPPED[0]);
    let err = ApplianceProfile::sync(&[edited.as_str()])
        .await
        .unwrap_err();
    assert!(err.to_string().contains("add a new version"), "{err}");
    assert_eq!(profile_file("lg-front-loader").version, 2);
}
