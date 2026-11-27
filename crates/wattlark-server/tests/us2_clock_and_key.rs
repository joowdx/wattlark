//! T043: server stops, host sleep, clock jumps (research.md R7) and a lost master key (T050).

mod common;

use axum::http::StatusCode;
use common::*;
use serde_json::json;

#[tokio::test]
async fn startup_after_a_5_minute_stop_creates_server_stopped_gaps_for_enabled_devices() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    let mac2 = "AA:BB:CC:DD:EE:02";
    t.add_plug("192.168.1.51", mac2);
    t.scan(f.shop, f.account).await;
    let d2 = t.register(f.shop, f.account, mac2, None).await.body["id"]
        .as_i64()
        .unwrap();
    t.run_secs(3).await;
    let last = t.last_reading_ms(f.device).await;
    // Device 2 was disabled before the stop: nothing was being witnessed for it.
    sqlx::query("UPDATE devices SET enabled = 0 WHERE id = ?")
        .bind(d2)
        .execute(t.store().writer())
        .await
        .unwrap();

    let t = t.restart_after(5 * 60_000).await;
    let started = t.now();
    t.run_secs(2).await;

    let ev = t.events_for(f.device).await;
    assert_eq!(ev.len(), 1, "{ev:?}");
    assert_eq!(ev[0].kind, "gap");
    assert_eq!(ev[0].cause.as_deref(), Some("server_stopped"));
    assert_eq!(ev[0].started_ms, last);
    assert_eq!(ev[0].ended_ms, Some(started));
    assert_eq!(ev[0].machine_id, Some(f.machine));
    assert!(t.events_for(d2).await.is_empty(), "disabled device: no gap");
    assert_eq!(t.count("server_runs").await, 2, "one row per start");
}

#[tokio::test]
async fn quick_restart_records_no_server_stopped_gap() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.run_secs(3).await;
    let t = t.restart_after(4_000).await;
    t.run_secs(3).await;
    assert!(t.events_for(f.device).await.is_empty());
}

#[tokio::test]
async fn events_left_open_by_a_stopped_server_close_at_its_last_heartbeat() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.run_secs(2).await;
    let last = t.last_reading_ms(f.device).await;
    f.plug.set(|s| {
        s.behaviour = wattlark_drivers::fake::Behaviour::Fail(
            wattlark_drivers::DriverError::Unreachable("no answer".into()),
        )
    });
    t.run_secs(12).await;
    let stopped_at = t.now();
    f.plug
        .set(|s| s.behaviour = wattlark_drivers::fake::Behaviour::Ok);
    let t = t.restart_after(60_000).await;
    t.run_secs(2).await;

    let ev = t.events_for(f.device).await;
    assert_eq!(ev.len(), 2, "{ev:?}");
    assert_eq!(ev[0].cause.as_deref(), Some("plug_unreachable"));
    assert_eq!(ev[0].started_ms, last);
    assert_eq!(
        ev[0].ended_ms,
        Some(stopped_at),
        "closed at the last heartbeat"
    );
    assert_eq!(ev[1].cause.as_deref(), Some("server_stopped"));
    assert_eq!(
        ev[1].started_ms, stopped_at,
        "no overlap with the earlier gap"
    );
}

#[tokio::test]
async fn host_sleep_records_server_stopped_gaps() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.run_secs(3).await;
    let last = t.last_reading_ms(f.device).await;

    t.clock.host_sleep(120_000);
    t.step().await;
    let woke = t.last_reading_ms(f.device).await;
    t.run_secs(6).await;

    let ev = t.events_for(f.device).await;
    assert_eq!(ev.len(), 1, "{ev:?}");
    assert_eq!(ev[0].cause.as_deref(), Some("server_stopped"));
    assert_eq!(ev[0].started_ms, last);
    assert_eq!(ev[0].ended_ms, Some(woke));
    assert!(
        t.shop_events(f.shop, "clock_adjusted").await.is_empty(),
        "sleep is not a clock change"
    );
}

#[tokio::test]
async fn a_2_minute_wall_clock_jump_creates_clock_adjusted_once_per_shop() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    let other = t.create_shop("Second").await;
    t.run_secs(3).await;

    t.clock.set_wall_by(120_000);
    t.run_secs(6).await;
    t.run_secs(10).await;

    for shop in [f.shop, other] {
        let ev = t.shop_events(shop, "clock_adjusted").await;
        assert_eq!(ev.len(), 1, "shop {shop}: {ev:?}");
        assert_eq!(ev[0].device_id, None);
        assert_eq!(ev[0].ended_ms, Some(ev[0].started_ms), "instant");
        assert!(ev[0].detail.contains("120"), "{}", ev[0].detail);
    }
    assert!(
        t.events_for(f.device).await.iter().all(|e| e.kind != "gap"),
        "a clock change is not a gap"
    );
}

#[tokio::test]
async fn small_wall_clock_corrections_are_ignored() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.run_secs(3).await;
    t.clock.set_wall_by(-30_000);
    t.run_secs(12).await;
    assert!(t.shop_events(f.shop, "clock_adjusted").await.is_empty());
}

#[tokio::test]
async fn missing_master_key_marks_accounts_needs_password_and_keeps_ciphertext() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.run_secs(3).await;
    let ct_sql = format!(
        "SELECT hex(password_ct) || hex(password_nonce) FROM vendor_accounts WHERE id = {}",
        f.account
    );
    let ct: String = sqlx::query_scalar(&ct_sql)
        .fetch_one(t.store().reader())
        .await
        .unwrap();
    let status_changes = format!(
        "SELECT count(*) FROM audit_log WHERE entity = 'account' AND action = 'status_change'
         AND entity_id = {} AND actor_user_id IS NULL",
        f.account
    );

    let t = t
        .restart_with(0, |dir| {
            std::fs::remove_file(dir.join("master.key")).unwrap();
        })
        .await;
    let calls = f.plug.calls();
    t.run_secs(12).await;

    let accounts = t.get(&format!("/api/shops/{}/accounts", f.shop)).await;
    assert_eq!(
        accounts.body[0]["status"], "needs_password",
        "{}",
        accounts.text
    );
    assert_eq!(t.scalar(&status_changes).await, 1);
    let ev = t.events_for(f.device).await;
    assert_eq!(ev.len(), 1, "{ev:?}");
    assert_eq!(ev[0].cause.as_deref(), Some("auth_failed"));
    assert_eq!(ev[0].ended_ms, None);
    assert_eq!(f.plug.calls(), calls, "nothing to log in with");
    let after: String = sqlx::query_scalar(&ct_sql)
        .fetch_one(t.store().reader())
        .await
        .unwrap();
    assert_eq!(after, ct, "ciphertext untouched");

    // Another restart with the same (new) key changes nothing more.
    let t = t.restart().await;
    t.run_secs(2).await;
    assert_eq!(t.scalar(&status_changes).await, 1);

    // The owner re-enters the password: recording resumes and the account is ok.
    let r = t
        .put(
            &format!("/api/accounts/{}/password", f.account),
            json!({ "password": TAPO_PASSWORD }),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text);
    t.run_secs(2).await;
    let accounts = t.get(&format!("/api/shops/{}/accounts", f.shop)).await;
    assert_eq!(accounts.body[0]["status"], "ok");
    assert_eq!(t.scalar(&status_changes).await, 2);
    let ev = t.events_for(f.device).await;
    assert!(ev.iter().all(|e| e.ended_ms.is_some()), "{ev:?}");
}
