//! 013 contracts/device-records.md `POST /contact` and the two headers: how a tablet knows that the
//! server is there, and how the server knows that a tablet is not.

use crate::f013_common;

use app::actions::{attendants, phones};
use app::models::{Phone, PhoneSession, PhoneStretch};
use app::services::{AuditGate, Secret};
use app::support::now_ms;
use f013_common::f010::{APP, PHONE_TOKEN, api_get, api_post, kit};
use f013_common::{Signed, contact, send, sign_in};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

const MINUTE: i64 = 60_000;

fn opening() -> Value {
    json!({ "opening_float_minor": 50_000 })
}

/// What `signed` learns at contact: its sign-in, then its session.
async fn states(app: &Application, signed: &Signed) -> (Value, Value) {
    let response = contact(app, true, 0, Some(signed.sign_in))
        .token(&signed.token)
        .await;
    response.assert_ok();
    let body = response.json();
    (body["sign_in"].clone(), body["session"].clone())
}

fn header(response: &TestResponse, name: &str) -> Option<i64> {
    response
        .header(name)
        .map(|value| value.parse().expect("a number"))
}

async fn tablet(id: laravel::str::Uuid) -> Phone {
    Phone::find_or_fail(id).await.unwrap()
}

#[laravel::test]
async fn f013_contact_tells_everything_the_tablet_needs(app: Application) {
    kit().await;
    let nobody = contact(&app, true, 0, None).await;
    nobody.assert_ok();
    // 014: any number, which changes with the orders.
    let body = nobody.json();
    let (queue, released) = (&body["queue_revision"], &body["released_revision"]);
    assert!(queue.is_i64() && released.is_i64());
    assert_eq!(
        body,
        json!({ "through": 0, "revoked": false, "sign_in": "none", "session": "none",
                "recording": true, "methods_revision": 1,
                "queue_revision": queue, "released_revision": released,
                "setup_revision": 0 })
    );

    let ana = sign_in(&app, "ana").await;
    let opened = ana.record(7, "shift_open", now_ms(), opening());
    send(&app, &[opened]).await.assert_ok();
    let signed = contact(&app, true, 0, Some(ana.sign_in))
        .token(&ana.token)
        .await;
    signed.assert_ok();
    assert_eq!(
        signed.json(),
        json!({ "through": 7, "revoked": false, "sign_in": "live", "session": "live",
                "recording": true, "methods_revision": 1,
                "queue_revision": queue, "released_revision": released,
                "setup_revision": 0 })
    );
}

#[laravel::test]
async fn f013_contact_tells_how_the_sign_in_and_the_session_ended(app: Application) {
    let kit = kit().await;
    let live = (json!("live"), json!("live"));

    let first = sign_in(&app, "ana").await;
    let again = sign_in(&app, "ana").await;
    assert_eq!(states(&app, &first).await.0, json!("signed_out"));
    assert_eq!(states(&app, &again).await, live);

    let ben = sign_in(&app, "ben").await;
    let replaced = (json!("live"), json!("replaced"));
    assert_eq!(states(&app, &again).await, replaced);

    let secret = Secret::new("another-password".into());
    attendants::set_password(kit.pos.owner.id, &kit.pos.ben, secret)
        .await
        .unwrap();
    let reset = (json!("password_reset"), json!("password_reset"));
    assert_eq!(states(&app, &ben).await, reset);

    let ana = sign_in(&app, "ana").await;
    attendants::set_enabled(kit.pos.owner.id, &kit.pos.ana, false)
        .await
        .unwrap();
    let disabled = (json!("disabled"), json!("disabled"));
    assert_eq!(states(&app, &ana).await, disabled);
}

#[laravel::test]
async fn f013_contact_knows_only_this_tablets_sign_ins(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    let other = Phone::factory()
        .recycle(&kit.pos.shop)
        .recycle(&kit.pos.owner)
        .token("another-token")
        .create()
        .await
        .unwrap();
    let response = app
        .post("/api/attendant/v1/contact")
        .header("x-wattlark-app", APP)
        .header("x-wattlark-phone", "another-token")
        .token(&ana.token)
        .json(json!({ "waiting": 0, "on_screen": true, "sign_in_id": ana.sign_in }))
        .await;
    response.assert_ok();
    response.assert_json_path("sign_in", json!("none"));
    response.assert_json_path("session", json!("none"));
    assert!(tablet(other.id).await.contact_due_ms.is_some());
    assert!(tablet(kit.phone.id).await.contact_due_ms.is_none());
}

#[laravel::test]
async fn f013_contact_answers_a_removed_tablet_but_not_an_unknown_one(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    phones::revoke(kit.pos.owner.id, &kit.phone, now_ms())
        .await
        .unwrap();
    let removed = contact(&app, true, 2, Some(ana.sign_in))
        .token(&ana.token)
        .await;
    removed.assert_ok();
    removed.assert_json_path("revoked", json!(true));
    removed.assert_json_path("sign_in", json!("revoked"));
    removed.assert_json_path("session", json!("revoked"));

    let unknown = app
        .post("/api/attendant/v1/contact")
        .header("x-wattlark-app", APP)
        .header("x-wattlark-phone", "nothing")
        .json(json!({ "waiting": 0, "on_screen": true, "sign_in_id": null }))
        .await;
    unknown.assert_status(401);
    unknown.assert_json_path("code", json!("not_enrolled"));
}

#[laravel::test]
async fn f013_contact_says_when_nothing_can_be_recorded(app: Application) {
    kit().await;
    app.swap(AuditGate::new(false));
    let response = contact(&app, true, 0, None).await;
    response.assert_ok();
    response.assert_json_path("recording", json!(false));
}

#[laravel::test]
async fn f013_contact_keeps_what_waits_and_when_the_next_is_due(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    app.travel(5.minutes());
    let used = PhoneSession::by_token(&ana.token).await.unwrap().unwrap();

    let before = now_ms();
    contact(&app, true, 3, Some(ana.sign_in))
        .token(&ana.token)
        .await
        .assert_ok();
    let phone = tablet(kit.phone.id).await;
    let seen = phone.last_seen_ms.unwrap();
    assert!((before..=now_ms()).contains(&seen));
    assert_eq!(phone.waiting, 3);
    assert_eq!(phone.contact_due_ms, Some(seen + MINUTE));
    assert_eq!(phone.app_version, f013_common::f010::APP.parse().ok());

    contact(&app, false, 0, Some(ana.sign_in)).await.assert_ok();
    let phone = tablet(kit.phone.id).await;
    assert_eq!(phone.waiting, 0);
    let seen = phone.last_seen_ms.unwrap();
    assert_eq!(phone.contact_due_ms, Some(seen + 35 * MINUTE));

    // The app asks by itself, so it is no use by the attendant.
    let after = PhoneSession::by_token(&ana.token).await.unwrap().unwrap();
    assert_eq!(after.last_active_ms, used.last_active_ms);

    let wrong = contact(&app, true, -1, None).await;
    wrong.assert_status(422);
    wrong.assert_json_path("code", json!("invalid"));
}

#[laravel::test]
async fn f013_contact_writes_one_stretch_after_a_missed_one(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    contact(&app, true, 0, None).await.assert_ok();
    app.travel(50.seconds());
    contact(&app, true, 0, None).await.assert_ok();
    assert_eq!(PhoneStretch::query().count().await.unwrap(), 0);
    let left = tablet(kit.phone.id).await.last_seen_ms.unwrap();

    // Another request that arrives first does not hide where it began.
    app.travel(20.minutes());
    api_get(&app, "/me", &ana.token).await.assert_ok();
    contact(&app, true, 0, None).await.assert_ok();
    contact(&app, true, 0, None).await.assert_ok();
    let stretches = PhoneStretch::query().get().await.unwrap();
    assert_eq!(stretches.len(), 1);
    let stretch = &stretches[0];
    assert_eq!(stretch.phone_id, kit.phone.id);
    assert_eq!(stretch.shop_id, kit.pos.shop.id);
    assert_eq!(stretch.from_ms, left);
    assert!(stretch.to_ms >= left + 20 * MINUTE);

    contact(&app, false, 0, None).await.assert_ok();
    app.travel(30.minutes());
    contact(&app, true, 0, None).await.assert_ok();
    assert_eq!(PhoneStretch::query().count().await.unwrap(), 1);
}

#[laravel::test]
async fn f013_contact_every_answer_tells_the_servers_time(app: Application) {
    kit().await;
    let ana = sign_in(&app, "ana").await;
    app.travel(7.hours());
    let before = now_ms();
    let answers = [
        contact(&app, true, 0, None).await,
        send(&app, &[]).await,
        api_get(&app, "/me", &ana.token).await,
        api_get(&app, "/me", "nothing").await,
        api_get(&app, "/machine-states", &ana.token).await,
        app.post("/api/attendant/v1/contact")
            .header("x-wattlark-phone", PHONE_TOKEN)
            .json(json!({}))
            .await,
    ];
    for (answer, status) in answers.iter().zip([200, 422, 200, 401, 200, 426]) {
        answer.assert_status(status);
        let told = header(answer, "x-wattlark-now").expect("the server's time");
        assert!((before..=now_ms()).contains(&told), "{status}: {told}");
    }
}

#[laravel::test]
async fn f013_contact_read_answers_tell_the_last_number_stored(app: Application) {
    kit().await;
    let ana = sign_in(&app, "ana").await;
    let reads = [
        "/me",
        "/catalogue",
        "/shifts/current",
        "/stock",
        "/queue",
        "/released-orders",
    ];
    let none = api_get(&app, "/me", &ana.token).await;
    assert_eq!(header(&none, "x-wattlark-through"), Some(0));

    let opened = ana.record(4, "shift_open", now_ms(), opening());
    send(&app, &[opened]).await.assert_ok();
    for path in reads {
        let answer = api_get(&app, path, &ana.token).await;
        answer.assert_ok();
        assert_eq!(header(&answer, "x-wattlark-through"), Some(4), "{path}");
    }
    let numbers = api_post(&app, "/order-numbers", &ana.token, json!({})).await;
    numbers.assert_ok();
    assert_eq!(header(&numbers, "x-wattlark-through"), Some(4));
    let states = api_get(&app, "/machine-states", &ana.token).await;
    assert_eq!(header(&states, "x-wattlark-through"), None);
}
