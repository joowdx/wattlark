//! 031 US3, contracts/owner-web.md: the owner sees which device can update and what comes first.

use crate::f010_common as common;
use crate::f031_common::offer;

use app::actions::phones;
use app::models::Phone;
use app::support::app_version::{SERVER, code_of};
use app::support::now_ms;
use common::{Kit, kit};
use laravel::cache;
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

async fn devices(app: &Application, kit: &Kit) -> AssertablePage {
    app.get(format!("/shops/{}/devices", kit.pos.shop.id))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
}

async fn device(kit: &Kit, name: &'static str, version: Option<i64>) -> Phone {
    Phone::factory()
        .recycle(&kit.pos.shop)
        .state(move |p, _| p.name(name).app_version(version))
        .create()
        .await
        .unwrap()
}

/// `[name, app_name, update_ready]` of each device but the kit's own.
fn shown(page: &AssertablePage) -> Vec<Value> {
    let rows = page.prop("phones").unwrap().as_array().unwrap().clone();
    let mut shown: Vec<_> = rows
        .iter()
        .filter(|p| p["name"].as_str().unwrap().starts_with("d-"))
        .map(|p| json!([p["name"], p["app_name"], p["update_ready"]]))
        .collect();
    shown.sort_by_key(ToString::to_string);
    shown
}

#[laravel::test]
async fn f031_as3_1_each_device_shows_its_version_and_whether_it_can_update(app: Application) {
    let kit = kit().await;
    device(&kit, "d-1 before", Some(14)).await;
    device(&kit, "d-2 same", code_of(SERVER)).await;
    device(&kit, "d-3 newer", code_of("99.0.0")).await;
    device(&kit, "d-4 never heard", None).await;
    let off = device(&kit, "d-5 off", Some(14)).await;
    phones::revoke(kit.pos.owner.id, &off, now_ms())
        .await
        .unwrap();

    let expected = |ready: bool| {
        vec![
            json!(["d-1 before", "14", ready]),
            json!(["d-2 same", SERVER, false]),
            json!(["d-3 newer", "99.0.0", false]),
            json!(["d-4 never heard", null, false]),
            json!(["d-5 off", "14", false]),
        ]
    };
    let page = devices(&app, &kit).await;
    assert_eq!(shown(&page), expected(false), "without an app to offer");
    page.equals("server_version", SERVER)
        .equals("newest_release", json!(null));

    let _folder = offer(&app, SERVER);
    assert_eq!(shown(&devices(&app, &kit).await), expected(true));
    let _folder = offer(&app, "99.0.0");
    assert_eq!(
        shown(&devices(&app, &kit).await),
        expected(false),
        "not supported"
    );
}

#[laravel::test]
async fn f031_as3_2_a_newer_release_is_named(app: Application) {
    let kit = kit().await;
    cache::put("releases.newest", "99.0.0".to_owned(), 30.days())
        .await
        .unwrap();
    devices(&app, &kit).await.equals("newest_release", "99.0.0");
    app.get("/api/attendant/v1/app").await.assert_json_path(
        "newest_release",
        json!({ "version": "99.0.0", "code": 990_000 }),
    );
}
