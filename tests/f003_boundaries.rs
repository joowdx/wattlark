//! 003 AS5-1 and SC-004: an attendant reaches nothing on the web (research R12); since 010 FR-023
//! the counter too is the owner's, and attendants use the app.

use crate::f003_common;

use std::process::Command;

use f003_common::*;
use laravel::testing::prelude::*;

/// Web paths an attendant may still reach: the guest pages, signing out and the icon that stands
/// beside sign-in (020).
const OPEN_TO_ALL: [&str; 4] = [
    "/login",
    "/logout",
    "/setup",
    "/shops/{shop}/icon/{version}",
];

/// They answer an attendant as if there were no such photo: `f021_fr017_only_the_owner_opens_a_photo_…`.
const AS_NOT_FOUND: &str = "/photos/";

/// `(method, uri)` of every route `route:list` reports.
fn routes() -> Vec<(String, String)> {
    let out = Command::new(env!("CARGO_BIN_EXE_wattlark"))
        .args(["route:list", "--json"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("route:list runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let list: Vec<serde_json::Value> = serde_json::from_slice(&out.stdout).unwrap();
    list.iter()
        .flat_map(|r| {
            let uri = r["uri"].as_str().unwrap().to_owned();
            r["methods"]
                .as_array()
                .unwrap()
                .iter()
                .map(|m| m.as_str().unwrap().to_uppercase())
                .filter(|m| m != "HEAD" && m != "ANY")
                .map(move |m| (m, uri.clone()))
                .collect::<Vec<_>>()
        })
        .collect()
}

async fn send(app: &Application, method: &str, path: &str, as_: &app::models::User) -> u16 {
    let request = match method {
        "GET" => app.get(path),
        "POST" => app.post(path),
        "PUT" => app.put(path),
        "PATCH" => app.patch(path),
        "DELETE" => app.delete(path),
        other => panic!("unexpected method {other}"),
    };
    request
        .acting_as(as_)
        .form([("name", "x")])
        .await
        .status()
        .as_u16()
}

#[laravel::test]
async fn f003_as5_1_owner_screens_refuse_an_attendant(app: Application) {
    let p = pos().await;
    for page in [
        "/counter",
        "/machines",
        "/meters",
        "/events",
        "/settings",
        "/status",
    ] {
        app.get(p.path(page))
            .acting_as(&p.ana)
            .await
            .assert_status(403);
    }
    for path in ["/", "/system"] {
        app.get(path).acting_as(&p.ana).await.assert_status(403);
    }

    let machines = count("machines").await;
    app.post(p.path("/machines"))
        .acting_as(&p.ana)
        .form([("name", "Washer 9"), ("kind", "washer")])
        .await
        .assert_status(403);
    assert_eq!(count("machines").await, machines);
    app.post(p.path("/sales"))
        .acting_as(&p.ana)
        .form([("shift_id", "")])
        .await
        .assert_status(403);
    assert_eq!(count("sales").await, 0);

    let r = app.get("/api/shops").acting_as(&p.ana).await;
    r.assert_status(403);
    assert_eq!(r.json()["error"], "forbidden");
    assert_eq!(r.json()["message"], "Not available for attendant accounts");
}

#[laravel::test]
async fn f003_sc004_every_owner_route_refuses_an_attendant(app: Application) {
    let p = pos().await;
    let any = laravel::str::uuid7().to_string();
    let mut checked = 0;
    for (method, uri) in routes() {
        let api = uri == "/api" || uri.starts_with("/api/");
        // The attendant app's own API (010).
        if uri.starts_with("/api/attendant/") || (!api && OPEN_TO_ALL.contains(&uri.as_str())) {
            continue;
        }
        let path = uri
            .replace("{shop}", &p.shop.id.to_string())
            .split('/')
            .map(|part| {
                if part.starts_with('{') {
                    any.as_str()
                } else {
                    part
                }
            })
            .collect::<Vec<_>>()
            .join("/");
        let status = send(&app, &method, &path, &p.ana).await;
        let refused = match uri.starts_with(AS_NOT_FOUND) {
            true => 404,
            false => 403,
        };
        assert_eq!(
            status, refused,
            "{method} {uri} answered {status} to an attendant"
        );
        checked += 1;
    }
    assert!(checked > 40, "only {checked} routes checked");
}

/// 004 SC-004: every reconciliation page, by its route, refuses an attendant.
#[laravel::test]
async fn f004_sc004_every_reconciliation_route_refuses_an_attendant(app: Application) {
    let p = pos().await;
    let any = laravel::str::uuid7().to_string();
    let ours: Vec<_> = routes()
        .into_iter()
        .filter(|(_, uri)| uri.contains("reconciliation"))
        .collect();
    assert_eq!(ours.len(), 3, "the shift, days and machine pages: {ours:?}");
    for (method, uri) in ours {
        let path = uri
            .replace("{shop}", &p.shop.id.to_string())
            .replace("{shift}", &any)
            .replace("{machine}", &any);
        let status = send(&app, &method, &path, &p.ana).await;
        assert_eq!(
            status, 403,
            "{method} {uri} answered {status} to an attendant"
        );
    }
}
