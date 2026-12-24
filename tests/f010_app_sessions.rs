//! US7 sign-in on a shop phone (AS7-2 to AS7-5, AS7-7, AS1-9, SC-005): who may sign in, every way
//! a session ends, and the phone named on what it records.

#[path = "f010_common/mod.rs"]
mod common;

use app::models::{AuditEntry, Phone};
use common::{APP, PASSWORD, PHONE_TOKEN, api_get, api_post, kit, sign_in};
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use serde_json::json;

fn sign_in_as(app: &Application, phone: Option<&str>, username: &str) -> TestRequest {
    let request = app
        .post("/api/attendant/v1/sessions")
        .header("x-wattlark-app", APP)
        .json(json!({ "username": username, "password": PASSWORD }));
    match phone {
        Some(token) => request.header("x-wattlark-phone", token),
        None => request,
    }
}

async fn ended_with(app: &Application, token: &str, code: &str) {
    let response = api_get(app, "/me", token).await;
    response.assert_status(401);
    response.assert_json_path("code", json!(code));
}

#[laravel::test]
async fn f010_as1_1_an_attendant_signs_in_on_an_enrolled_phone(app: Application) {
    let kit = kit().await;
    let response = sign_in_as(&app, Some(PHONE_TOKEN), "ana").await;
    response.assert_status(201);
    response.assert_json_path("user.name", json!("ana"));
    response.assert_json_path("idle_limit_ms", json!(900_000));
    let token = response.json()["session_token"]
        .as_str()
        .unwrap()
        .to_owned();

    let me = api_get(&app, "/me", &token).await;
    me.assert_status(200);
    me.assert_json_path("phone.name", json!("Counter phone"));
    let phone = Phone::find_or_fail(kit.phone.id).await.unwrap();
    assert_eq!(phone.app_version, Some(1));
    assert!(phone.last_seen_ms.is_some());
}

#[laravel::test]
async fn f010_as7_2_an_unenrolled_or_revoked_phone_cannot_sign_in(app: Application) {
    let kit = kit().await;
    for phone in [None, Some("not-a-phone")] {
        let response = sign_in_as(&app, phone, "ana").await;
        response.assert_status(401);
        response.assert_json_path("code", json!("not_enrolled"));
    }

    app.delete(format!("/phones/{}", kit.phone.id))
        .acting_as(&kit.pos.owner)
        .await
        .assert_redirect();
    let response = sign_in_as(&app, Some(PHONE_TOKEN), "ana").await;
    response.assert_status(401);
    response.assert_json_path("code", json!("not_enrolled"));
}

#[laravel::test]
async fn f010_as7_3_the_owner_cannot_sign_in_on_the_app(app: Application) {
    let kit = kit().await;
    let response = sign_in_as(&app, Some(PHONE_TOKEN), &kit.pos.owner.username).await;
    response.assert_status(403);
    response.assert_json_path("code", json!("owner_account"));
}

#[laravel::test]
async fn f010_as7_4_an_attendant_of_another_shop_is_refused(app: Application) {
    kit().await;
    let response = sign_in_as(&app, Some(PHONE_TOKEN), "cora").await;
    response.assert_status(403);
    response.assert_json_path("code", json!("wrong_shop"));
}

#[laravel::test]
async fn f010_a_wrong_password_is_refused_and_throttled(app: Application) {
    kit().await;
    let wrong = || {
        app.post("/api/attendant/v1/sessions")
            .header("x-wattlark-app", APP)
            .header("x-wattlark-phone", PHONE_TOKEN)
            .json(json!({ "username": "ana", "password": "nope" }))
    };
    for _ in 0..5 {
        let response = wrong().await;
        response.assert_status(401);
        response.assert_json_path("code", json!("bad_credentials"));
    }
    let response = wrong().await;
    response.assert_status(429);
    response.assert_json_path("code", json!("throttled"));
}

#[laravel::test]
async fn f010_as7_5_revoking_a_phone_ends_its_session_at_once(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    app.delete(format!("/phones/{}", kit.phone.id))
        .acting_as(&kit.pos.owner)
        .await
        .assert_redirect();

    ended_with(&app, &token, "revoked").await;
    let phone = Phone::find_or_fail(kit.phone.id).await.unwrap();
    assert_eq!(phone.revoked_by, Some(kit.pos.owner.id));
    let audit = AuditEntry::query()
        .filter(AuditEntry::entity_id.eq(phone.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (audit.entity.as_str(), audit.action.as_str()),
        ("phone", "revoke")
    );
}

#[laravel::test]
async fn f010_as1_9_a_session_idle_for_fifteen_minutes_stays_open(app: Application) {
    kit().await;
    let token = sign_in(&app, "ana").await;
    app.travel(8.hours());
    // Changed by 013: the app locks with a PIN after the limit the server names.
    let me = api_get(&app, "/me", &token).await;
    me.assert_status(200);
    me.assert_json_path("idle_limit_ms", json!(900_000));
}

#[laravel::test]
async fn f010_disabling_or_a_new_password_ends_app_sessions(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    let ben = sign_in(&app, "ben").await;

    app.patch(format!("/users/{}", kit.pos.ana.id))
        .acting_as(&kit.pos.owner)
        .form([("enabled", "0")])
        .await
        .assert_redirect();
    ended_with(&app, &ana, "disabled").await;

    app.put(format!("/users/{}/password", kit.pos.ben.id))
        .acting_as(&kit.pos.owner)
        .form([
            ("password", "a-new-password"),
            ("password_confirmation", "a-new-password"),
        ])
        .await
        .assert_redirect();
    ended_with(&app, &ben, "password_reset").await;
}

#[laravel::test]
async fn f010_signing_out_ends_the_session(app: Application) {
    kit().await;
    let token = sign_in(&app, "ana").await;
    app.delete("/api/attendant/v1/sessions/current")
        .header("x-wattlark-app", APP)
        .token(&token)
        .await
        .assert_status(204);
    ended_with(&app, &token, "signed_out").await;
}

#[laravel::test]
async fn f010_sc005_every_wrong_party_is_refused(app: Application) {
    let kit = kit().await;
    let cases = [
        (None, "ana", 401, "not_enrolled"),
        (Some("unknown"), "ana", 401, "not_enrolled"),
        (
            Some(PHONE_TOKEN),
            kit.pos.owner.username.as_str(),
            403,
            "owner_account",
        ),
        (Some(PHONE_TOKEN), "cora", 403, "wrong_shop"),
    ];
    for (phone, user, status, code) in cases {
        let response = sign_in_as(&app, phone, user).await;
        response.assert_status(status);
        response.assert_json_path("code", json!(code));
        assert!(response.json().get("session_token").is_none());
    }
}

#[laravel::test]
async fn f010_as7_7_owner_sees_the_device_on_app_records(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    let shift = api_post(&app, "/shifts", &token, json!({ "float_minor": 0 }))
        .await
        .json();
    let line = json!({ "item_id": kit.product.id, "quantity": 1, "shown_minor": 1_500 });
    let sale = json!({ "submit_key": "draft-0007-0007-0001", "payment": "cash", "lines": [line] });
    let sale = api_post(&app, "/sales", &token, sale).await.json();
    let path = format!("/sales/{}/void-requests", sale["id"].as_str().unwrap());
    api_post(&app, &path, &token, json!({ "reason": "wrong item" }))
        .await
        .assert_status(201);
    let line = json!({ "item_id": kit.product.id, "quantity": 6 });
    let stock_in =
        json!({ "submit_key": "stock-0007-0007-01", "type": "stock_in", "entries": [line] });
    api_post(&app, "/stock-entries", &token, stock_in)
        .await
        .assert_status(201);

    let device = json!("Counter phone");
    app.get(format!("/shifts/{}", shift["id"].as_str().unwrap()))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
        .equals("shift.attendant", "ana")
        .equals("shift.opened_device", device.clone())
        .equals("sales.0.recorded_by", "ana")
        .equals("sales.0.device", device.clone())
        .equals("sales.0.voids.0.requested_by", "ana")
        .equals("sales.0.voids.0.device", device.clone());
    let page = app
        .get(format!("/items/{}/stock", kit.product.id))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia();
    let entries = page.prop("entries").unwrap().as_array().unwrap().clone();
    assert_eq!(entries[0]["entry"]["type"], "stock_in");
    assert_eq!(entries[0]["recorded_by"], "ana");
    assert_eq!(entries[0]["device"], device);
    let opening = entries.last().unwrap();
    assert_eq!(opening["device"], json!(null), "made on the web");
}
