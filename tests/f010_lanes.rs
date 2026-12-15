//! US7 lanes (AS7-6, FR-020): attendants sell only from the app; the owner keeps the browser
//! counter; an app too old for the server is told to update.

#[path = "f010_common/mod.rs"]
mod common;

use common::{PASSWORD, PHONE_TOKEN, kit};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

#[laravel::test]
async fn f010_as7_6_an_attendant_cannot_sign_in_on_the_web(app: Application) {
    kit().await;
    app.post("/login")
        .from("/login")
        .form([("username", "ana"), ("password", PASSWORD)])
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Login")
        .satisfies("errors", |errors: Value| {
            errors
                .to_string()
                .contains("Use the Wattlark app on the shop's phone.")
        });
}

#[laravel::test]
async fn f010_as7_6_every_web_counter_route_refuses_an_attendant(app: Application) {
    let kit = kit().await;
    let p = &kit.pos;
    let shift = common::f003::open_shift(&app, &p.owner, p).await;
    let line = p.line(&p.wash, 1).await;
    let sale = common::f003::sell(&app, &p.owner, p, &shift, None, &[line]).await;

    app.get(p.path("/counter"))
        .acting_as(&p.ana)
        .await
        .assert_forbidden();
    let writes = [
        p.path("/shifts"),
        format!("/shifts/{}/sales", shift.id),
        format!("/shifts/{}/closing", shift.id),
        format!("/sales/{}/void-requests", sale.id),
    ];
    for path in writes {
        app.post(&path)
            .acting_as(&p.ana)
            .form([("float", "500.00")])
            .await
            .assert_forbidden();
    }

    app.get(p.path("/counter"))
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .component("Counter");
}

#[laravel::test]
async fn f010_fr020_an_old_app_is_refused_before_anything_else(app: Application) {
    kit().await;
    for (path, phone) in [("/enrolments", None), ("/sessions", Some(PHONE_TOKEN))] {
        let mut request = app
            .post(format!("/api/attendant/v1{path}"))
            .header("x-wattlark-app", "0")
            .json(json!({ "code": "ZZZZ-ZZZZ", "username": "ana", "password": PASSWORD }));
        if let Some(token) = phone {
            request = request.header("x-wattlark-phone", token);
        }
        let response = request.await;
        response.assert_status(426);
        response.assert_json_path("code", json!("app_outdated"));
    }
    let missing = app.post("/api/attendant/v1/sessions").await;
    missing.assert_status(426);
}
