//! 005 AS3-4: a plug disabled from the Plugs page stops recording, and the status page says
//! disabled, not a fault; enabled again it records again.

mod f001_api_common;

use app::models::AuditEntry;
use f001_api_common::*;
use laravel::testing::prelude::*;

async fn last_reading_ms(device: i64) -> i64 {
    scalar(&format!(
        "SELECT max(ts_ms) FROM readings WHERE device_id = {device}"
    ))
    .await
}

#[laravel::test]
async fn f005_as3_4_disable_plug_shows_disabled_not_fault(app: Application) {
    let t = Api::with_owner(&app).await;
    let f = t.register_plug().await;
    t.run_secs(2).await;
    let owner = t.owner();
    let plugs = format!("/shops/{}/plugs", f.shop);

    app.post(format!("/plugs/{}/disable", f.device))
        .acting_as(owner)
        .from(&plugs)
        .follow_redirects()
        .await
        .assert_inertia()
        .url(&plugs)
        .equals("devices.0.id", f.device)
        .equals("devices.0.enabled", false);

    t.run_secs(1).await;
    let last = last_reading_ms(f.device).await;
    t.run_secs(15).await;
    assert_eq!(last_reading_ms(f.device).await, last, "still recording");
    app.get(format!("/shops/{}/status", f.shop))
        .acting_as(owner)
        .await
        .assert_inertia()
        .equals("machines.0.id", f.machine)
        .equals("machines.0.device.enabled", false)
        .equals("machines.0.device.state", "disabled")
        .equals("machines.0.device.gap_cause", serde_json::Value::Null);

    app.post(format!("/plugs/{}/enable", f.device))
        .acting_as(owner)
        .from(&plugs)
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("devices.0.enabled", true);
    t.run_secs(3).await;
    assert!(last_reading_ms(f.device).await > last);
    let audits: Vec<String> = AuditEntry::query()
        .order_by(AuditEntry::seq.desc())
        .get()
        .await
        .unwrap()
        .into_iter()
        .take(2)
        .map(|e| format!("{}/{}", e.entity, e.action))
        .collect();
    assert_eq!(audits, ["device/enable", "device/disable"]);
    t.recorder.stop_all().await;
}
