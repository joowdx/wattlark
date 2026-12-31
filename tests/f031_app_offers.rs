//! 031 contracts/attendant-api.md: what the server says of its app, and the app itself.

use crate::f010_common as common;
use crate::f031_common::{FILE, offer};

use app::http::middleware::{MIN_APP_VERSION, is_supported};
use app::services::AuditGate;
use app::support::app_version::{SERVER, code_of};
use common::{PHONE_TOKEN, kit};
use laravel::testing::prelude::*;
use serde_json::json;

const APP: &str = "/api/attendant/v1/app";

fn own() -> i64 {
    code_of(SERVER).unwrap()
}

#[laravel::test]
async fn f031_fr006_the_server_says_what_it_offers_and_supports(app: Application) {
    kit().await;
    let _folder = offer(&app, SERVER);
    let answer = app.get(APP).await;
    assert_eq!(answer.header("x-wattlark-api"), Some("1"));
    assert!(answer.header("x-wattlark-now").is_some());
    assert_eq!(answer.header("cache-control"), Some("no-store"));
    // The whole of it: nothing about the shop is said to someone who is not signed in.
    assert_eq!(
        answer.json(),
        json!({
            "server": { "version": SERVER, "code": own() },
            "offer": {
                "version": SERVER,
                "code": own(),
                "supported": true,
                "size": FILE.len(),
                "sha256": "0a".repeat(32),
                "certificate": "0b".repeat(32),
                "whats_new": ["Orders are given back in parts."],
            },
            "newest_release": null,
        })
    );
}

#[laravel::test]
async fn f031_fr006_a_server_without_an_app_says_so(app: Application) {
    kit().await;
    app.get(APP)
        .await
        .assert_ok()
        .assert_json_path("offer", json!(null))
        .assert_json_path("server.version", json!(SERVER));
    app.get(format!("{APP}/{SERVER}")).await.assert_status(404);
}

#[laravel::test]
async fn f031_sc002_an_app_newer_than_the_server_is_not_supported(app: Application) {
    kit().await;
    let _folder = offer(&app, "99.0.0");
    app.get(APP)
        .await
        .assert_ok()
        .assert_json_path("offer.supported", json!(false));
}

#[test]
fn f031_sc002_supported_is_from_the_oldest_app_to_the_servers_own() {
    let codes = [
        MIN_APP_VERSION - 1,
        MIN_APP_VERSION,
        own() - 1,
        own(),
        own() + 1,
    ];
    let supported = codes.map(is_supported);
    assert_eq!(supported, [false, true, true, true, false]);
}

#[laravel::test]
async fn f031_as1_4_an_app_that_is_too_old_still_gets_the_update(app: Application) {
    kit().await;
    let _folder = offer(&app, SERVER);
    app.get("/api/attendant/v1/me")
        .header("x-wattlark-app", "5")
        .header("authorization", format!("Bearer {PHONE_TOKEN}"))
        .await
        .assert_status(426);

    let file = format!("{APP}/{SERVER}");
    for address in [APP, &file] {
        app.get(address)
            .header("x-wattlark-app", "5")
            .await
            .assert_ok();
        app.get(address).await.assert_ok();
    }
    // It records nothing, so a broken change history does not stop it.
    app.swap(AuditGate::new(false));
    app.get(APP).await.assert_ok();
    app.get(&file).await.assert_ok();
}

#[laravel::test]
async fn f031_fr009_the_file_is_given_whole_or_in_parts(app: Application) {
    kit().await;
    let _folder = offer(&app, SERVER);
    let whole = app.get(format!("{APP}/{SERVER}")).await;
    let length = FILE.len().to_string();
    assert_eq!(
        whole.header("content-type"),
        Some("application/vnd.android.package-archive")
    );
    assert_eq!(whole.header("content-length"), Some(length.as_str()));
    assert_eq!(whole.header("x-wattlark-api"), Some("1"));
    assert_eq!(whole.text().as_bytes(), FILE);

    let part = app
        .get(format!("{APP}/{SERVER}"))
        .header("range", "bytes=0-1")
        .await;
    part.assert_status(206);
    assert_eq!(part.text(), "PK");

    for other in ["0.0.1", "..%2Fapp.json", "app.json"] {
        app.get(format!("{APP}/{other}")).await.assert_status(404);
    }
}

/// 023 AS3-4 holds for these two as well.
#[laravel::test]
async fn f031_fr006_a_server_with_no_owner_says_nothing(app: Application) {
    let _folder = offer(&app, SERVER);
    for address in [APP.to_owned(), format!("{APP}/{SERVER}")] {
        app.get(address)
            .await
            .assert_status(403)
            .assert_json_path("code", json!("not_set_up"));
    }
}
