//! SC-008 through the API: a broken audit chain turns configuration writes off, both when the
//! owner asks for a verify and when the server starts again.

use crate::f001_api_common;

use app::models::AuditEntry;
use app::services::AuditGate;
use f001_api_common::*;
use laravel::testing::prelude::*;
use serde_json::json;

async fn tamper(sql: &str) {
    for trigger in [
        "audit_log_no_update",
        "audit_log_no_delete",
        "audit_log_chain",
    ] {
        exec(&format!("DROP TRIGGER {trigger}")).await;
    }
    exec(sql).await;
}

async fn assert_write_refused(t: &Api) {
    let r = t
        .post(
            "/api/shops",
            json!({ "name": "Another", "time_zone": "UTC" }),
        )
        .await;
    r.assert_status(503);
    assert_eq!(r.json()["error"], "audit_broken");
}

#[laravel::test]
async fn broken_chain_refuses_writes_now_and_after_restart(app: Application) {
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Shop").await;
    t.create_account(shop, TAPO_USERNAME, TAPO_PASSWORD).await;
    t.create_machine(shop, "Washer 1").await;
    t.create_machine(shop, "Washer 2").await;
    assert!(count("audit_log").await >= 5);
    assert_eq!(t.get("/api/audit/verify").await.json()["ok"], true);

    let mut chain = AuditEntry::page(u64::MAX, None).await.unwrap();
    chain.reverse();
    let second = chain[1].id;
    tamper(&format!(
        "UPDATE audit_log SET entity_id = '{}' WHERE id = '{second}'",
        laravel::str::uuid7()
    ))
    .await;
    let before = count("audit_log").await;

    let r = t.get("/api/audit/verify").await;
    r.assert_ok();
    assert_eq!(r.json()["ok"], false);
    assert_eq!(r.json()["first_bad_id"], second.to_string());
    assert_write_refused(&t).await;
    let machine = json!({ "name": "Dryer", "kind": "dryer" });
    t.post(&format!("/api/shops/{shop}/machines"), machine)
        .await
        .assert_status(503);
    assert_eq!(t.get("/api/health").await.json()["audit_ok"], false);

    // A restarted server has no remembered result; it verifies at boot, as `serve` does.
    let gate = app.swap(AuditGate::default());
    gate.verify().await.unwrap();
    assert_eq!(t.get("/api/health").await.json()["audit_ok"], false);
    assert_write_refused(&t).await;
    t.get("/api/audit").await.assert_ok();
    assert_eq!(count("audit_log").await, before);
}

#[laravel::test]
async fn a_meter_is_not_switched_while_the_chain_is_broken(app: Application) {
    let t = Api::with_owner(&app).await;
    let f = t.register_meter().await;
    let enabled = format!("SELECT enabled FROM meters WHERE id = '{}'", f.device);
    let before = count("audit_log").await;
    app.swap(AuditGate::new(false));

    let meters = format!("/shops/{}/meters", f.shop);
    for action in ["disable", "enable"] {
        let r = t
            .post(&format!("/api/meters/{}/{action}", f.device), json!({}))
            .await;
        r.assert_status(503);
        assert_eq!(r.json()["error"], "audit_broken");

        app.post(format!("/meters/{}/{action}", f.device))
            .acting_as(t.owner())
            .from(&meters)
            .follow_redirects()
            .await
            .assert_inertia()
            .equals("errors._code", "audit_broken");
    }
    assert_eq!(scalar(&enabled).await, 1);
    assert_eq!(count("audit_log").await, before);
}
