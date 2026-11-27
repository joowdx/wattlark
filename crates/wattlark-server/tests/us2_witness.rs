//! T042: US2 — every loss of metering is recorded with its cause (US2-AS1 … US2-AS8).

mod common;

use axum::http::{Method, StatusCode};
use common::*;
use serde_json::json;
use wattlark_drivers::DriverError;
use wattlark_drivers::fake::Behaviour;
use wattlark_server::netdiag::Diagnosis;
use wattlark_server::store::events::EventRow;

fn gaps(ev: &[EventRow]) -> Vec<&EventRow> {
    ev.iter().filter(|e| e.kind == "gap").collect()
}

fn of_kind<'a>(ev: &'a [EventRow], kind: &str) -> Vec<&'a EventRow> {
    ev.iter().filter(|e| e.kind == kind).collect()
}

fn unreachable_plug() -> Behaviour {
    Behaviour::Fail(DriverError::Unreachable("no answer".into()))
}

/// First reading of `device` at or after `ms`.
async fn first_reading_from(t: &TestApp, device: i64, ms: i64) -> i64 {
    t.scalar(&format!(
        "SELECT min(ts_ms) FROM readings WHERE device_id = {device} AND ts_ms >= {ms}"
    ))
    .await
}

#[tokio::test]
async fn us2_as1_unplug_records_plug_restarted_gap() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.run_secs(5).await;
    let last = t.last_reading_ms(f.device).await;

    // Unplugged for 60 s: no answer at all, then it boots with a fresh on-time.
    f.plug.set(|s| s.behaviour = unreachable_plug());
    t.run_secs(60).await;
    let unplugged_until = t.now();
    f.plug.set(|s| {
        s.behaviour = Behaviour::Ok;
        s.on_time_s = 3;
    });
    t.run_secs(3).await;

    let ev = t.events_for(f.device).await;
    let g = gaps(&ev);
    assert_eq!(g.len(), 1, "one gap: {ev:?}");
    let g = g[0];
    assert_eq!(g.cause.as_deref(), Some("plug_restarted"), "{g:?}");
    assert_eq!(g.started_ms, last);
    let back = first_reading_from(&t, f.device, unplugged_until).await;
    assert_eq!(g.ended_ms, Some(back));
    assert!(back - g.started_ms >= 60_000);
    assert_eq!(g.machine_id, Some(f.machine));
    assert!(
        of_kind(&ev, "plug_restarted").is_empty(),
        "the restart refines the gap, no second event"
    );
}

#[tokio::test]
async fn us2_as2_plug_off_wifi_records_plug_unreachable_until_readings_resume() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.run_secs(3).await;
    let last = t.last_reading_ms(f.device).await;

    f.plug.set(|s| s.behaviour = unreachable_plug());
    t.run_secs(15).await;
    let ev = t.events_for(f.device).await;
    let g = gaps(&ev);
    assert_eq!(g.len(), 1, "{ev:?}");
    assert_eq!(g[0].cause.as_deref(), Some("plug_unreachable"));
    assert_eq!(g[0].started_ms, last);
    assert_eq!(g[0].ended_ms, None, "open while the plug is away");
    assert_eq!(
        t.diag.calls(),
        vec![Some(PLUG_IP.to_string())],
        "diagnosed once"
    );

    t.run_secs(30).await;
    let ev = t.events_for(f.device).await;
    assert_eq!(gaps(&ev).len(), 1, "still one gap");
    assert_eq!(gaps(&ev)[0].ended_ms, None);

    let back_from = t.now();
    f.plug.set(|s| s.behaviour = Behaviour::Ok);
    t.run_secs(2).await;
    let ev = t.events_for(f.device).await;
    let g = gaps(&ev);
    assert_eq!(g.len(), 1);
    assert_eq!(g[0].cause.as_deref(), Some("plug_unreachable"));
    assert_eq!(
        g[0].ended_ms,
        Some(first_reading_from(&t, f.device, back_from).await)
    );
}

#[tokio::test]
async fn us2_as3_server_network_loss_is_server_offline() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.run_secs(3).await;

    t.lan.set_reachable(false);
    t.diag.set_default(Diagnosis::ServerOffline(
        "server has no route to the plug's network".into(),
    ));
    t.run_secs(15).await;
    t.lan.set_reachable(true);
    t.run_secs(2).await;

    let ev = t.events_for(f.device).await;
    let g = gaps(&ev);
    assert_eq!(g.len(), 1, "{ev:?}");
    assert_eq!(g[0].cause.as_deref(), Some("server_offline"));
    assert!(g[0].ended_ms.is_some());
    assert!(g[0].detail.contains("no route"), "{}", g[0].detail);
}

#[tokio::test]
async fn us2_as4_server_stopped_for_5_minutes_records_server_stopped_for_every_plug() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    let mac2 = "AA:BB:CC:DD:EE:02";
    t.add_plug("192.168.1.51", mac2);
    assert_eq!(t.scan(f.shop, f.account).await.status, StatusCode::OK);
    let r = t.register(f.shop, f.account, mac2, None).await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.text);
    let d2 = r.body["id"].as_i64().unwrap();
    t.run_secs(5).await;
    let last = [
        t.last_reading_ms(f.device).await,
        t.last_reading_ms(d2).await,
    ];

    let t = t.restart_after(5 * 60_000).await;
    let restarted_at = t.now();
    t.run_secs(3).await;

    for (dev, last) in [f.device, d2].into_iter().zip(last) {
        let ev = t.events_for(dev).await;
        let g = gaps(&ev);
        assert_eq!(g.len(), 1, "device {dev}: {ev:?}");
        assert_eq!(g[0].cause.as_deref(), Some("server_stopped"));
        assert_eq!(g[0].started_ms, last);
        let ended = g[0].ended_ms.expect("closed");
        assert!(ended >= restarted_at, "covers the whole stop");
        assert!(ended - last >= 5 * 60_000);
        let next = first_reading_from(&t, dev, last + 1).await;
        assert!(ended <= next, "does not cover readings");
    }
}

#[tokio::test]
async fn us2_as5_changed_password_records_auth_failed_and_retries_once_a_minute() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.run_secs(3).await;
    let last = t.last_reading_ms(f.device).await;
    let status_changes = format!(
        "SELECT count(*) FROM audit_log WHERE entity = 'account' AND action = 'status_change'
         AND entity_id = {} AND actor_user_id IS NULL",
        f.account
    );

    // Changed in the TP-Link app: the stored password no longer works.
    f.plug.set(|s| s.password = "changed-in-the-app-9".into());
    let calls_before = f.plug.calls();
    let mut attempts_at = Vec::new();
    for s in 0..130 {
        let c = f.plug.calls();
        t.step().await;
        if f.plug.calls() > c {
            attempts_at.push(s);
        }
    }
    assert!(
        attempts_at.windows(2).all(|w| w[1] - w[0] >= 60),
        "retries at most once a minute: {attempts_at:?}"
    );
    assert!(
        (2..=3).contains(&(f.plug.calls() - calls_before)),
        "it keeps retrying: {attempts_at:?}"
    );

    let ev = t.events_for(f.device).await;
    let g = gaps(&ev);
    assert_eq!(g.len(), 1, "{ev:?}");
    assert_eq!(g[0].cause.as_deref(), Some("auth_failed"));
    assert_eq!(g[0].started_ms, last);
    assert_eq!(g[0].ended_ms, None);

    let accounts = t.get(&format!("/api/shops/{}/accounts", f.shop)).await;
    assert_eq!(
        accounts.body[0]["status"], "needs_password",
        "{}",
        accounts.text
    );
    assert_eq!(t.scalar(&status_changes).await, 1, "one entry going down");

    // The owner enters the new password: the next poll works and the account is ok again.
    let r = t
        .put(
            &format!("/api/accounts/{}/password", f.account),
            json!({ "password": "changed-in-the-app-9" }),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text);
    t.run_secs(2).await;
    let ev = t.events_for(f.device).await;
    let g = gaps(&ev);
    assert_eq!(g.len(), 1);
    assert_eq!(g[0].cause.as_deref(), Some("auth_failed"));
    assert!(g[0].ended_ms.is_some(), "closed when readings resume");
    let accounts = t.get(&format!("/api/shops/{}/accounts", f.shop)).await;
    assert_eq!(accounts.body[0]["status"], "ok");
    assert_eq!(t.scalar(&status_changes).await, 2, "one entry each way");
    let data: Vec<String> = sqlx::query_scalar(
        "SELECT data FROM audit_log WHERE action = 'status_change' ORDER BY seq",
    )
    .fetch_all(t.store().reader())
    .await
    .unwrap();
    assert!(
        data[0].contains("needs_password") && data[1].contains("\"ok\""),
        "{data:?}"
    );
}

#[tokio::test]
async fn us2_as6_relay_switched_off_records_relay_off_until_back_on() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.run_secs(3).await;

    f.plug.set(|s| {
        s.relay_on = false;
        s.on_time_s = 0;
    });
    t.step().await;
    let off_at = t.now();
    t.run_secs(20).await;
    let ev = t.events_for(f.device).await;
    let off = of_kind(&ev, "relay_off");
    assert_eq!(off.len(), 1, "{ev:?}");
    assert_eq!(off[0].started_ms, off_at);
    assert_eq!(off[0].ended_ms, None);

    f.plug.set(|s| {
        s.relay_on = true;
        s.on_time_s = 0;
    });
    t.step().await;
    let on_at = t.now();
    t.run_secs(3).await;
    let ev = t.events_for(f.device).await;
    let off = of_kind(&ev, "relay_off");
    assert_eq!(off.len(), 1);
    assert_eq!(off[0].ended_ms, Some(on_at));
    assert_eq!(off[0].machine_id, Some(f.machine));
    assert!(gaps(&ev).is_empty(), "readings never stopped: {ev:?}");
    assert!(
        of_kind(&ev, "plug_restarted").is_empty(),
        "a seen switch-off is not a restart"
    );
}

#[tokio::test]
async fn us2_as7_restart_within_the_threshold_records_plug_restarted() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.run_secs(3).await;

    // Power blip between two polls: correct reading, but the on-time restarted.
    f.plug.set(|s| s.on_time_s = 1);
    t.step().await;
    let at = t.now();
    t.run_secs(3).await;

    // Short outage, well under the 10 s threshold, then back with a fresh on-time.
    f.plug.set(|s| s.behaviour = unreachable_plug());
    t.run_secs(4).await;
    f.plug.set(|s| {
        s.behaviour = Behaviour::Ok;
        s.on_time_s = 2;
    });
    t.run_secs(2).await;

    let ev = t.events_for(f.device).await;
    assert!(gaps(&ev).is_empty(), "{ev:?}");
    let r = of_kind(&ev, "plug_restarted");
    assert_eq!(r.len(), 2, "{ev:?}");
    assert_eq!(r[0].started_ms, at);
    assert_eq!(r[0].ended_ms, Some(at), "instant event");
    assert!(r[0].cause.is_none());
    assert!(
        r[1].detail.contains("cannot be ruled out"),
        "{}",
        r[1].detail
    );
}

#[tokio::test]
async fn us2_as8_events_cannot_be_edited_or_deleted() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.run_secs(3).await;
    f.plug.set(|s| s.behaviour = unreachable_plug());
    t.run_secs(12).await;
    f.plug.set(|s| s.behaviour = Behaviour::Ok);
    t.run_secs(2).await;
    let ev = t.events_for(f.device).await;
    let g = gaps(&ev)[0].clone();
    assert!(g.ended_ms.is_some());

    // Through the API: there is no way to change or remove an event.
    for m in [Method::DELETE, Method::PATCH, Method::PUT] {
        let r = t
            .call(m.clone(), &format!("/api/events/{}", g.id), Some(json!({})))
            .await;
        assert!(
            r.status == StatusCode::NOT_FOUND || r.status == StatusCode::METHOD_NOT_ALLOWED,
            "{m} → {}",
            r.status
        );
    }

    // Straight at the database: refused too.
    let w = t.store().writer();
    for sql in [
        format!("DELETE FROM events WHERE id = {}", g.id),
        format!("UPDATE events SET cause = 'plug_error' WHERE id = {}", g.id),
        format!(
            "UPDATE events SET ended_ms = ended_ms + 1 WHERE id = {}",
            g.id
        ),
        format!(
            "UPDATE events SET started_ms = started_ms + 1 WHERE id = {}",
            g.id
        ),
        format!(
            "UPDATE events SET detail = 'nothing happened' WHERE id = {}",
            g.id
        ),
    ] {
        assert!(sqlx::query(&sql).execute(w).await.is_err(), "{sql}");
    }
    assert_eq!(t.events_for(f.device).await, ev, "unchanged");
}
