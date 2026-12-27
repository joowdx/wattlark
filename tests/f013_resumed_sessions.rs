//! 013 US4: a tablet that signed its attendant in offline gets a session with the sign-in's key
//! (contracts/device-records.md `POST /sessions/resumed`).

use crate::f013_common;

use app::models::{AuditEntry, EndReason, PhoneSession, PhoneSignIn, Shift};
use f013_common::f010::{APP, PHONE_TOKEN, api_get, kit, stored};
use f013_common::{Signed, sign_in, stored_sign_in};
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use laravel::time::ToSpan;
use serde_json::json;

fn resume(app: &Application, signed: &Signed, key: &str) -> TestRequest {
    app.post("/api/attendant/v1/sessions/resumed")
        .header("x-wattlark-app", APP)
        .header("x-wattlark-phone", PHONE_TOKEN)
        .json(json!({ "sign_in_id": signed.sign_in, "sign_in_key": key }))
}

fn refused_with(response: &TestResponse, code: &str) {
    response.assert_status(401);
    response.assert_json_path("code", json!(code));
}

#[laravel::test]
async fn f013_as4_1_the_key_of_a_sign_in_opens_a_session(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    let (sign_ins, audited) = (
        PhoneSignIn::query().count().await.unwrap(),
        AuditEntry::query().count().await.unwrap(),
    );
    app.travel(8.hours());

    let response = resume(&app, &ana, &ana.key).await;

    response.assert_status(201);
    let body = response.json();
    assert_eq!(body["user"]["id"], json!(ana.user));
    assert_eq!(body["sign_in_id"], json!(ana.sign_in));
    assert_eq!(body["sign_in_key"], json!(ana.key), "the same key goes on");
    assert!(body["idle_limit_ms"].is_i64());
    let token = body["session_token"].as_str().unwrap();
    assert_ne!(token, ana.token);
    api_get(&app, "/me", token).await.assert_status(200);

    let session = PhoneSession::by_token(token).await.unwrap().unwrap();
    assert_eq!(session.sign_in_id, Some(ana.sign_in));
    assert_eq!(session.phone_id, kit.phone.id);
    assert_eq!(PhoneSignIn::query().count().await.unwrap(), sign_ins);
    assert!(stored_sign_in(ana.sign_in).await.ended_ms.is_none());
    assert_eq!(AuditEntry::query().count().await.unwrap(), audited);
}

#[laravel::test]
async fn f013_as4_1_resuming_replaces_the_session_and_leaves_the_shift(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    let ben = sign_in(&app, "ben").await;
    let float = json!({ "opening_float_minor": 0 });
    stored(&app, &ben.token, "shift_open", float).await;

    resume(&app, &ana, &ana.key).await.assert_status(201);

    let replaced = PhoneSession::by_token(&ben.token).await.unwrap().unwrap();
    assert_eq!(replaced.end_reason, Some(EndReason::Replaced));
    let open = Shift::open_in(kit.pos.shop.id).await.unwrap().unwrap();
    assert_eq!(open.opened_by, kit.pos.ben.id);
}

#[laravel::test]
async fn f013_as7_8_a_reset_password_opens_no_session(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    app.put(format!("/users/{}/password", kit.pos.ana.id))
        .acting_as(&kit.pos.owner)
        .form([
            ("password", "a-new-password"),
            ("password_confirmation", "a-new-password"),
        ])
        .await
        .assert_redirect();
    refused_with(&resume(&app, &ana, &ana.key).await, "password_reset");
}

#[laravel::test]
async fn f013_as7_8_a_disabled_attendant_opens_no_session(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    app.patch(format!("/users/{}", kit.pos.ana.id))
        .acting_as(&kit.pos.owner)
        .form([("enabled", "0")])
        .await
        .assert_redirect();
    refused_with(&resume(&app, &ana, &ana.key).await, "disabled");
}

#[laravel::test]
async fn f013_as7_8_a_revoked_tablet_opens_no_session(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    app.delete(format!("/devices/{}", kit.phone.id))
        .acting_as(&kit.pos.owner)
        .await
        .assert_redirect();
    refused_with(&resume(&app, &ana, &ana.key).await, "revoked");
}

#[laravel::test]
async fn f013_as4_1_a_renewed_sign_in_opens_no_session(app: Application) {
    kit().await;
    let earlier = sign_in(&app, "ana").await;
    sign_in(&app, "ana").await;
    refused_with(&resume(&app, &earlier, &earlier.key).await, "signed_out");
}

#[laravel::test]
async fn f013_as4_1_a_wrong_key_is_refused_and_throttled(app: Application) {
    kit().await;
    let ana = sign_in(&app, "ana").await;
    let ben = sign_in(&app, "ben").await;
    for _ in 0..5 {
        refused_with(&resume(&app, &ana, &ben.key).await, "bad_credentials");
    }
    let response = resume(&app, &ana, &ana.key).await;
    response.assert_status(429);
    response.assert_json_path("code", json!("throttled"));
    let live = PhoneSession::by_token(&ben.token).await.unwrap().unwrap();
    assert!(live.ended_ms.is_none(), "a refusal ends nobody's session");
}

#[laravel::test]
async fn f013_as4_1_a_sign_in_of_another_tablet_opens_no_session(app: Application) {
    let kit = kit().await;
    let mut ana = sign_in(&app, "ana").await;
    ana.key = "a-key-kept-on-another-tablet".into();
    let elsewhere = PhoneSignIn::factory()
        .recycle(&kit.pos.shop)
        .recycle(&kit.pos.ana)
        .key(&ana.key)
        .create()
        .await
        .unwrap();
    ana.sign_in = elsewhere.id;
    refused_with(&resume(&app, &ana, &ana.key).await, "bad_credentials");
}
