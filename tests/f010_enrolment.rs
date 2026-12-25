//! US7 enrolment (AS7-1): the owner's one-time code and the app redeeming it.

#[path = "f010_common/mod.rs"]
mod common;
mod f015_common;

use app::actions::enrolments;
use app::models::{AuditEntry, EnrolmentCode, Phone, token_hash};
use common::{APP, enrol, kit};
use f015_common::{assert_has_wattlarks_mark, read_back};
use laravel::testing::prelude::*;
use serde_json::json;

async fn code(kit: &common::Kit, name: &str) -> String {
    let (_, shown) = enrolments::create(
        kit.pos.owner.id,
        kit.pos.shop.id,
        name,
        app::support::now_ms(),
    )
    .await
    .unwrap();
    shown
}

#[laravel::test]
async fn f010_as7_1_the_owner_sees_a_code_once_with_its_qr(app: Application) {
    let kit = kit().await;
    let page = format!("/shops/{}/devices", kit.pos.shop.id);
    let response = app
        .post(format!("/shops/{}/devices/enrolments", kit.pos.shop.id))
        .acting_as(&kit.pos.owner)
        .from(&page)
        .form([("phone_name", "Till 2")])
        .follow_redirects()
        .await;
    response
        .assert_inertia()
        .component("Phones")
        .flash("enrolment.phone_name", "Till 2")
        .has_flash("enrolment.code")
        .has_flash("enrolment.qr_svg")
        .has_flash("enrolment.link")
        .has_flash("enrolment.expires_ms")
        .has("fingerprint")
        .missing("phones.0.token_hash");

    let stored = EnrolmentCode::query().first().await.unwrap().unwrap();
    assert_eq!(stored.expires_ms - stored.created_ms, 600_000);
    assert!(stored.used_ms.is_none());

    app.get(&page)
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
        .missing_flash("enrolment");
}

#[laravel::test]
async fn f010_as7_1_the_qr_link_carries_host_code_and_fingerprint(app: Application) {
    let kit = kit().await;
    let response = app
        .post(format!("/shops/{}/devices/enrolments", kit.pos.shop.id))
        .acting_as(&kit.pos.owner)
        .form([("phone_name", "Till 2")])
        .follow_redirects()
        .await;
    let flash = response.assert_inertia().page().flash["enrolment"].clone();
    let code = flash["code"].as_str().unwrap();
    let fingerprint = app::http::handlers::phones::fingerprint().unwrap();
    assert_eq!(code.len(), 9, "shown as XXXX-XXXX");
    assert_eq!(
        flash["link"],
        json!(format!(
            "wattlark://enrol?h=localhost:8721&c={code}&p={fingerprint}"
        ))
    );
    let picture = flash["qr_svg"].as_str().unwrap();
    assert_eq!(flash["link"], read_back(picture));
    assert_has_wattlarks_mark(picture);
}

#[laravel::test]
async fn f010_as7_1_a_code_is_redeemed_once_for_a_device_token(app: Application) {
    let kit = kit().await;
    let shown = code(&kit, "Till 2").await;

    let body = enrol(&app, &shown.to_lowercase().replace('-', " ")).await;
    let token = body["phone_token"].as_str().unwrap();
    assert_eq!(body["phone_name"], "Till 2");
    assert_eq!(body["idle_limit_ms"], 900_000);
    assert_eq!(body["shop"]["name"], json!(kit.pos.shop.name));
    let phone = Phone::by_token(token).await.unwrap().unwrap();
    assert_eq!(phone.token_hash, token_hash(token));
    assert_eq!(phone.enrolled_by, kit.pos.owner.id);
    assert_eq!(phone.app_version, Some(1));
    let audit = AuditEntry::query()
        .filter(AuditEntry::entity_id.eq(phone.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (audit.entity.as_str(), audit.action.as_str()),
        ("phone", "enrol")
    );

    let again = app
        .post("/api/attendant/v1/enrolments")
        .header("x-wattlark-app", APP)
        .json(json!({ "code": shown }))
        .await;
    again.assert_status(409);
    again.assert_json_path("code", json!("code_used"));
}

#[laravel::test]
async fn f010_as7_1_an_expired_or_unknown_code_is_refused_alike(app: Application) {
    let kit = kit().await;
    let shown = code(&kit, "Till 2").await;
    app.travel(10.minutes());

    let expired = app
        .post("/api/attendant/v1/enrolments")
        .header("x-wattlark-app", APP)
        .json(json!({ "code": shown }))
        .await;
    expired.assert_status(409);
    expired.assert_json_path("code", json!("code_expired"));

    let unknown = app
        .post("/api/attendant/v1/enrolments")
        .header("x-wattlark-app", APP)
        .json(json!({ "code": "ZZZZ-ZZZZ" }))
        .await;
    unknown.assert_status(422);
    unknown.assert_json_path("code", json!("invalid"));
    assert_eq!(
        unknown.json()["message"],
        expired.json()["message"],
        "no oracle between unknown and expired"
    );
    assert_eq!(Phone::query().count().await.unwrap(), 1);
}

#[laravel::test]
async fn f010_as7_1_redeeming_is_throttled(app: Application) {
    kit().await;
    for _ in 0..10 {
        app.post("/api/attendant/v1/enrolments")
            .header("x-wattlark-app", APP)
            .json(json!({ "code": "ZZZZ-ZZZZ" }))
            .await
            .assert_status(422);
    }
    let response = app
        .post("/api/attendant/v1/enrolments")
        .header("x-wattlark-app", APP)
        .json(json!({ "code": "ZZZZ-ZZZZ" }))
        .await;
    response.assert_status(429);
    response.assert_json_path("code", json!("throttled"));
    assert!(response.header("retry-after").is_some());
}

#[laravel::test]
async fn f010_as7_1_no_code_is_made_for_a_name_in_use(app: Application) {
    let kit = kit().await;
    let page = format!("/shops/{}/devices", kit.pos.shop.id);
    enrol(&app, &code(&kit, "Till 2").await).await;
    app.post(format!("{page}/enrolments"))
        .acting_as(&kit.pos.owner)
        .from(&page)
        .form([("phone_name", " Till 2 ")])
        .await
        .assert_redirect_back_with_errors(&["phone_name", "_code"]);
    assert_eq!(EnrolmentCode::query().count().await.unwrap(), 1);
}

#[laravel::test]
async fn f010_as7_1_the_second_of_two_codes_for_one_name_is_refused(app: Application) {
    let kit = kit().await;
    let (first, second) = (code(&kit, "Till 2").await, code(&kit, "Till 2").await);
    assert_eq!(enrol(&app, &first).await["phone_name"], "Till 2");
    let refused = enrol(&app, &second).await;
    assert_eq!(refused["code"], "name_taken");
    assert!(refused["message"].as_str().unwrap().contains("Till 2"));
}
