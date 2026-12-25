//! 017 US2: a newer app or a newer server never ends the enrolment of a tablet.

mod f013_common;
#[path = "f017_common/on_file.rs"]
mod on_file;

use app::actions::phones;
use app::support::now_ms;
use f013_common::f010::f003::ledger::{audit_catalogue, audit_stock};
use f013_common::f010::tls;
use f013_common::f010::{APP, Kit, PASSWORD, PHONE_TOKEN, api_get, kit};
use f013_common::{Signed, opening, sachets, sign_in};
use http_body_util::{BodyExt, Full};
use hyper::Request;
use hyper::body::Bytes;
use laravel::testing::prelude::*;
use on_file::{Computer, Running};
use serde_json::{Value, json};

/// Calls the attendant API as a tablet on the shop's network does; `token` is of its attendant.
async fn call(server: &Running, path: &str, token: Option<&str>, body: Value) -> (u16, Value) {
    let mut request = Request::post(format!("/api/attendant/v1{path}"))
        .header("host", server.address.to_string())
        .header("content-type", "application/json")
        .header("accept", "application/json")
        .header("x-wattlark-app", APP)
        .header("x-wattlark-phone", PHONE_TOKEN);
    if let Some(token) = token {
        request = request.header("authorization", format!("Bearer {token}"));
    }
    let body = Full::new(Bytes::from(body.to_string()));
    let response = tls::send(server.address, request.body(body).unwrap()).await;
    let status = response.status().as_u16();
    let answer = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&answer).unwrap_or(Value::Null),
    )
}

/// The time as the program has it.
async fn now(server: &Running) -> i64 {
    server.app.scope(async || now_ms()).await
}

async fn contact(server: &Running, ana: &Signed) -> (u16, Value) {
    let asked = json!({ "waiting": 0, "on_screen": true, "sign_in_id": ana.sign_in });
    call(server, "/contact", Some(&ana.token), asked).await
}

/// A shop with a tablet on which Ana is signed in.
async fn shop_with_a_tablet(computer: &Computer) -> (Kit, Signed) {
    let app = computer.app();
    app.scope(async || {
        let kit = kit().await;
        audit_catalogue(&kit.pos.owner, &kit.pos.shop).await;
        audit_stock(&kit.pos.owner, &kit.pos.shop).await;
        let ana = sign_in(&app, "ana").await;
        (kit, ana)
    })
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn f017_as2_4_a_tablet_goes_on_with_a_newer_server() {
    let computer = Computer::new();
    let (_, ana) = shop_with_a_tablet(&computer).await;
    let before = computer.start(0).await;
    let (address, fingerprint) = (before.address, before.fingerprint.clone());
    assert_eq!(contact(&before, &ana).await.0, 200);
    before.stop().await;

    let newer = computer.start(address.port()).await;
    assert_eq!((newer.address, &newer.fingerprint), (address, &fingerprint));
    let (status, standing) = contact(&newer, &ana).await;
    assert_eq!(status, 200, "{standing}");
    assert_eq!(standing["revoked"], false);
    assert_eq!(
        (&standing["sign_in"], &standing["session"]),
        (&json!("live"), &json!("live"))
    );

    let record = ana.record(1, "shift_open", now(&newer).await, opening());
    let sent = json!({ "attended": true, "records": [record] });
    let (status, answer) = call(&newer, "/records", Some(&ana.token), sent).await;
    assert_eq!(
        (status, &answer["results"][0]["result"]),
        (200, &json!("stored")),
        "{answer}"
    );
    newer.stop().await;
}

#[laravel::test]
async fn f017_as2_5_an_app_that_is_too_old_works_again_with_the_same_token(app: Application) {
    kit().await;
    let ana = sign_in(&app, "ana").await;
    api_get(&app, "/me", &ana.token)
        .header("x-wattlark-app", "5")
        .await
        .assert_status(426)
        .assert_json(json!({ "code": "app_outdated" }));

    let updated = api_get(&app, "/me", &ana.token).await;
    updated.assert_ok();
    let standing = f013_common::contact(&app, true, 0, Some(ana.sign_in))
        .token(&ana.token)
        .await
        .json();
    assert_eq!(
        (&standing["revoked"], &standing["session"]),
        (&json!(false), &json!("live"))
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn f017_as2_6_a_removed_device_stays_removed() {
    let computer = Computer::new();
    let (kit, ana) = shop_with_a_tablet(&computer).await;
    let owner = kit.pos.owner.id;
    computer
        .app()
        .scope(async || phones::revoke(owner, &kit.phone, now_ms()).await)
        .await
        .unwrap();

    let newer = computer.start(0).await;
    let (_, standing) = contact(&newer, &ana).await;
    assert_eq!(standing["revoked"], true, "{standing}");
    let account = json!({ "username": "ana", "password": PASSWORD });
    let (status, refused) = call(&newer, "/sessions", None, account).await;
    assert_eq!((status, &refused["code"]), (401, &json!("not_enrolled")));
    newer.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn f017_sc003_five_starts_in_a_row_ask_for_no_enrolment() {
    let computer = Computer::new();
    let (kit, ana) = shop_with_a_tablet(&computer).await;
    let mut port = 0;
    for start in 1..=5 {
        let server = computer.start(port).await;
        port = server.address.port();
        let (status, standing) = contact(&server, &ana).await;
        assert_eq!(
            (status, &standing["session"], &standing["through"]),
            (200, &json!("live"), &json!(start - 1)),
            "start {start}: {standing}"
        );

        // What was made on the tablet while the server was away.
        let made_ms = now(&server).await;
        let waited = match start {
            1 => ana.record(1, "shift_open", made_ms, opening()),
            _ => ana.record(start, "sale", made_ms, sachets(&kit, 1)),
        };
        let sent = json!({ "attended": false, "records": [waited] });
        let (_, answer) = call(&server, "/records", None, sent).await;
        assert_eq!(answer["results"][0]["result"], "stored", "{answer}");
        server.stop().await;
    }
}
