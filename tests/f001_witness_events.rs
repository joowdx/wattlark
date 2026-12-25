//! 001 US2 (old `us2_witness.rs`, second half): a changed meter password, a switched-off relay and
//! meter restarts are recorded, and recorded events cannot be changed (US2-AS5 … US2-AS8).

mod f001_recorder_common;

use app::actions::accounts;
use app::models::{Account, AccountStatus, AuditEntry, EventKind, GapCause};
use app::services::{DriverError, Secret};
use app::support::fake::Behaviour;
use f001_recorder_common::*;
use laravel::db;
use laravel::testing::prelude::*;

fn unreachable_meter() -> Behaviour {
    Behaviour::Fail(DriverError::Unreachable("no answer".into()))
}

#[laravel::test]
async fn us2_as5_changed_password_records_auth_failed_and_retries_once_a_minute(_app: Application) {
    let t = Rig::new().await;
    let f = t.register_meter().await;
    t.run_secs(3).await;
    let last = last_reading_ms(f.device).await;

    // Changed in the TP-Link app: the stored password no longer works.
    f.meter.set(|s| s.password = "changed-in-the-app-9".into());
    let calls_before = f.meter.calls();
    let mut attempts_at = Vec::new();
    for s in 0..130 {
        let c = f.meter.calls();
        t.step().await;
        if f.meter.calls() > c {
            attempts_at.push(s);
        }
    }
    assert!(
        attempts_at.windows(2).all(|w| w[1] - w[0] >= 60),
        "retries at most once a minute: {attempts_at:?}"
    );
    assert!(
        (2..=3).contains(&(f.meter.calls() - calls_before)),
        "it keeps retrying: {attempts_at:?}"
    );

    let ev = events_for(f.device).await;
    let g = gaps(&ev);
    assert_eq!(g.len(), 1, "{ev:?}");
    assert_eq!(g[0].cause, Some(GapCause::AuthFailed));
    assert_eq!(g[0].started_ms, last);
    assert_eq!(g[0].ended_ms, None);

    let account = Account::find(f.account).await.unwrap().unwrap();
    assert_eq!(account.status, AccountStatus::NeedsPassword);
    assert_eq!(status_changes(f.account).await, 1, "one entry going down");

    // The owner enters the new password: the next poll works and the account is ok again.
    let password = Secret::new("changed-in-the-app-9".into());
    accounts::set_password(
        t.owner.id,
        &account,
        password,
        &t.secrets,
        &t.recorder,
        t.now(),
    )
    .await
    .unwrap();
    t.run_secs(2).await;
    let ev = events_for(f.device).await;
    let g = gaps(&ev);
    assert_eq!(g.len(), 1);
    assert_eq!(g[0].cause, Some(GapCause::AuthFailed));
    assert!(g[0].ended_ms.is_some(), "closed when readings resume");
    let account = Account::find(f.account).await.unwrap().unwrap();
    assert_eq!(account.status, AccountStatus::Ok);
    assert_eq!(status_changes(f.account).await, 2, "one entry each way");
    let mut data: Vec<String> = AuditEntry::page(u64::MAX, None)
        .await
        .unwrap()
        .into_iter()
        .filter(|e| e.action == "status_change")
        .map(|e| e.data)
        .collect();
    data.reverse();
    assert!(
        data[0].contains("needs_password") && data[1].contains("\"ok\""),
        "{data:?}"
    );
    t.stop().await;
}

#[laravel::test]
async fn us2_as6_relay_switched_off_records_relay_off_until_back_on(_app: Application) {
    let t = Rig::new().await;
    let f = t.register_meter().await;
    t.run_secs(3).await;

    f.meter.set(|s| {
        s.relay_on = false;
        s.on_time_s = 0;
    });
    t.step().await;
    let off_at = t.now();
    t.run_secs(20).await;
    let ev = events_for(f.device).await;
    let off = of_kind(&ev, EventKind::RelayOff);
    assert_eq!(off.len(), 1, "{ev:?}");
    assert_eq!(off[0].started_ms, off_at);
    assert_eq!(off[0].ended_ms, None);

    f.meter.set(|s| {
        s.relay_on = true;
        s.on_time_s = 0;
    });
    t.step().await;
    let on_at = t.now();
    t.run_secs(3).await;
    let ev = events_for(f.device).await;
    let off = of_kind(&ev, EventKind::RelayOff);
    assert_eq!(off.len(), 1);
    assert_eq!(off[0].ended_ms, Some(on_at));
    assert_eq!(off[0].machine_id, Some(f.machine));
    assert!(gaps(&ev).is_empty(), "readings never stopped: {ev:?}");
    assert!(
        of_kind(&ev, EventKind::MeterRestarted).is_empty(),
        "a seen switch-off is not a restart"
    );
    t.stop().await;
}

#[laravel::test]
async fn us2_as7_restart_within_the_threshold_records_meter_restarted(_app: Application) {
    let t = Rig::new().await;
    let f = t.register_meter().await;
    t.run_secs(3).await;

    // Power blip between two polls: correct reading, but the on-time restarted.
    f.meter.set(|s| s.on_time_s = 1);
    t.step().await;
    let at = t.now();
    t.run_secs(3).await;

    // Short outage, well under the 10 s threshold, then back with a fresh on-time.
    f.meter.set(|s| s.behaviour = unreachable_meter());
    t.run_secs(4).await;
    f.meter.set(|s| {
        s.behaviour = Behaviour::Ok;
        s.on_time_s = 2;
    });
    t.run_secs(2).await;

    let ev = events_for(f.device).await;
    assert!(gaps(&ev).is_empty(), "{ev:?}");
    let r = of_kind(&ev, EventKind::MeterRestarted);
    assert_eq!(r.len(), 2, "{ev:?}");
    assert_eq!(r[0].started_ms, at);
    assert_eq!(r[0].ended_ms, Some(at), "instant event");
    assert!(r[0].cause.is_none());
    assert!(
        r[1].detail.contains("cannot be ruled out"),
        "{}",
        r[1].detail
    );
    t.stop().await;
}

async fn exec(sql: &str) -> Result<u64, String> {
    db::default_connection()
        .map_err(|e| e.to_string())?
        .query(db::sqlx::AssertSqlSafe(sql.to_owned()))
        .update()
        .await
        .map_err(|e| e.to_string())
}

#[laravel::test]
async fn us2_as8_events_cannot_be_edited_or_deleted(app: Application) {
    let t = Rig::new().await;
    let f = t.register_meter().await;
    t.run_secs(3).await;
    f.meter.set(|s| s.behaviour = unreachable_meter());
    t.run_secs(12).await;
    f.meter.set(|s| s.behaviour = Behaviour::Ok);
    t.run_secs(2).await;
    t.stop().await;
    let ev = format!("{:?}", events_for(f.device).await);
    let g = gaps(&events_for(f.device).await)[0].clone();
    assert!(g.ended_ms.is_some());

    // Through the API: there is no way to change or remove an event.
    let path = format!("/api/events/{}", g.id);
    for (m, r) in [
        ("DELETE", app.delete(&path).acting_as(&t.owner).await),
        (
            "PATCH",
            app.patch(&path).acting_as(&t.owner).json(json!({})).await,
        ),
        (
            "PUT",
            app.put(&path).acting_as(&t.owner).json(json!({})).await,
        ),
    ] {
        r.assert_client_error();
        let code = r.json()["error"].as_str().unwrap_or_default().to_owned();
        assert!(
            code == "not_found" || code == "method_not_allowed",
            "{m} → {code}"
        );
    }

    // Straight at the database: refused too.
    for sql in [
        format!("DELETE FROM events WHERE id = '{}'", g.id),
        format!(
            "UPDATE events SET cause = 'meter_error' WHERE id = '{}'",
            g.id
        ),
        format!(
            "UPDATE events SET ended_ms = ended_ms + 1 WHERE id = '{}'",
            g.id
        ),
        format!(
            "UPDATE events SET started_ms = started_ms + 1 WHERE id = '{}'",
            g.id
        ),
        format!(
            "UPDATE events SET detail = 'nothing happened' WHERE id = '{}'",
            g.id
        ),
    ] {
        assert!(exec(&sql).await.is_err(), "{sql}");
    }
    assert_eq!(format!("{:?}", events_for(f.device).await), ev, "unchanged");
}
