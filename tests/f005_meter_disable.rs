//! 005 AS3-4: a meter disabled from the Meters page stops recording, and the status page says
//! disabled, not a fault; enabled again it records again.
use laravel::str::Uuid;

use crate::f001_api_common;

use app::models::AuditEntry;
use f001_api_common::*;
use laravel::testing::prelude::*;

async fn last_reading_ms(device: Uuid) -> i64 {
    scalar(&format!(
        "SELECT max(ts_ms) FROM readings WHERE channel_id IN (SELECT id FROM meter_channels WHERE meter_id = '{device}')"
    ))
    .await
}

#[laravel::test]
async fn f005_as3_4_disable_meter_shows_disabled_not_fault(app: Application) {
    let t = Api::with_owner(&app).await;
    let f = t.register_meter().await;
    t.run_secs(2).await;
    let owner = t.owner();
    let meters = format!("/shops/{}/meters", f.shop);

    app.post(format!("/meters/{}/disable", f.device))
        .acting_as(owner)
        .from(&meters)
        .follow_redirects()
        .await
        .assert_inertia()
        .url(&meters)
        .equals("meters.0.id", f.device)
        .equals("meters.0.enabled", false);

    t.run_secs(1).await;
    let last = last_reading_ms(f.device).await;
    t.run_secs(15).await;
    assert_eq!(last_reading_ms(f.device).await, last, "still recording");
    app.get(format!("/shops/{}/status", f.shop))
        .acting_as(owner)
        .await
        .assert_inertia()
        .equals("machines.0.id", f.machine)
        .equals("machines.0.meter.enabled", false)
        .equals("machines.0.meter.state", "disabled")
        .equals("machines.0.meter.gap_cause", serde_json::Value::Null);

    app.post(format!("/meters/{}/enable", f.device))
        .acting_as(owner)
        .from(&meters)
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("meters.0.enabled", true);
    t.run_secs(3).await;
    assert!(last_reading_ms(f.device).await > last);
    let audits: Vec<String> = AuditEntry::page(2, None)
        .await
        .unwrap()
        .into_iter()
        .take(2)
        .map(|e| format!("{}/{}", e.entity, e.action))
        .collect();
    assert_eq!(audits, ["meter/enable", "meter/disable"]);
    t.recorder.stop_all().await;
}
