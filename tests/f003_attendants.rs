//! 003 AS2-1 to AS2-4 and SC-007: the owner adds, disables and resets attendants; a change ends
//! their sessions at once (research R11) and the password is never shown. Attendants sign in on
//! the shop's phone; the browser refuses them (010 FR-023).

use crate::f010_common;
use crate::leaks;

use app::models::{AuditEntry, Shift, User};
use f010_common::f003::*;
use f010_common::{APP, PHONE_TOKEN, api_get, kit};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use leaks::{Logs, assert_nowhere, kept};
use serde_json::json;

const TYPED: &str = "counter-pass-2026";

async fn sign_in(app: &Application, username: &str, password: &str) -> TestResponse {
    app.post("/login")
        .from("/login")
        .form([("username", username), ("password", password)])
        .await
}

/// Signs in on the kit's phone as the app does.
async fn app_sign_in(app: &Application, username: &str, password: &str) -> TestResponse {
    app.post("/api/attendant/v1/sessions")
        .header("x-wattlark-app", APP)
        .header("x-wattlark-phone", PHONE_TOKEN)
        .json(json!({ "username": username, "password": password }))
        .await
}

/// A session token from the app's sign-in.
fn token(r: &TestResponse) -> String {
    r.json()["session_token"]
        .as_str()
        .unwrap_or_else(|| panic!("sign-in refused: {}", r.json()))
        .to_owned()
}

/// Signing in fails the way a wrong password does.
async fn refused(app: &Application, username: &str, password: &str) {
    app.post("/login")
        .from("/login")
        .form([("username", username), ("password", password)])
        .follow_redirects()
        .await
        .assert_guest()
        .assert_inertia()
        .equals("errors._code", "bad_credentials");
}

async fn last_entry(id: laravel::str::Uuid) -> AuditEntry {
    AuditEntry::query()
        .filter(AuditEntry::entity_id.eq(id))
        .order_by(AuditEntry::id.desc())
        .first()
        .await
        .unwrap()
        .unwrap()
}

async fn user(username: &str) -> User {
    User::query()
        .filter(User::username.eq(username.to_owned()))
        .first()
        .await
        .unwrap()
        .unwrap()
}

#[laravel::test]
async fn f003_as2_1_owner_adds_an_attendant_who_can_sign_in(app: Application) {
    let k = kit().await;
    let p = &k.pos;
    let list = p.path("/attendants");
    let form = [
        ("username", "dina"),
        ("password", TYPED),
        ("password_confirmation", TYPED),
    ];
    app.post(&list)
        .acting_as(&p.owner)
        .from(&list)
        .form(form)
        .await
        .assert_redirect_to(&list);
    let dina = user("dina").await;
    assert!(dina.is_attendant() && dina.enabled);
    assert_eq!(dina.shop_id, Some(p.shop.id));

    let entry = last_entry(dina.id).await;
    assert_eq!(
        (entry.entity.as_str(), entry.action.as_str()),
        ("user", "create")
    );
    assert_eq!(
        entry.data_json(),
        json!({ "username": "dina", "role": "attendant", "shop_id": p.shop.id })
    );

    let login = app_sign_in(&app, "dina", TYPED).await;
    api_get(&app, "/me", &token(&login)).await.assert_ok();
    // Not in the browser.
    app.post("/login")
        .from("/login")
        .form([("username", "dina"), ("password", TYPED)])
        .follow_redirects()
        .await
        .assert_guest()
        .assert_inertia()
        .equals("errors._code", "use_the_app");

    app.get(&list)
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .component("Attendants")
        .first("attendants", |a| {
            a.equals("username", "ana")
                .equals("enabled", true)
                .equals("open_shift", false)
                .etc()
        });
}

#[laravel::test]
async fn f003_as2_2_a_taken_login_is_refused(app: Application) {
    let p = pos().await;
    let list = p.path("/attendants");
    let users = count("users").await;
    for taken in ["owner", "ben", "cora"] {
        let form = [
            ("username", taken),
            ("password", TYPED),
            ("password_confirmation", TYPED),
        ];
        app.post(&list)
            .acting_as(&p.owner)
            .from(&list)
            .form(form)
            .follow_redirects()
            .await
            .assert_inertia()
            .has("errors.username");
    }
    assert_eq!(count("users").await, users);
}

#[laravel::test]
async fn f003_as2_3_disabling_ends_sessions_and_keeps_the_shift(app: Application) {
    let k = kit().await;
    let p = &k.pos;
    let shift = Shift::factory()
        .recycle(&p.shop)
        .recycle(&p.ana)
        .create()
        .await
        .unwrap();
    let first = token(&app_sign_in(&app, "ana", "password").await);
    let second = k.session(&p.ana).await;
    for session in [&first, &second] {
        api_get(&app, "/me", session).await.assert_ok();
    }

    let list = p.path("/attendants");
    app.patch(format!("/users/{}", p.ana.id))
        .acting_as(&p.owner)
        .from(&list)
        .form([("enabled", "0")])
        .await
        .assert_redirect_to(&list);

    for session in [&first, &second] {
        api_get(&app, "/me", session).await.assert_status(401);
    }
    app_sign_in(&app, "ana", "password")
        .await
        .assert_status(401);
    refused(&app, "ana", "password").await;
    assert!(Shift::find(shift.id).await.unwrap().unwrap().is_open());
    let entry = last_entry(p.ana.id).await;
    assert_eq!(entry.action, "disable");

    // The owner's own account is not an attendant to manage.
    app.patch(format!("/users/{}", p.owner.id))
        .acting_as(&p.owner)
        .from(&list)
        .form([("enabled", "0")])
        .await
        .assert_status(404);
}

#[laravel::test]
async fn f003_as2_4_a_new_password_ends_sessions(app: Application) {
    let k = kit().await;
    let p = &k.pos;
    let phone = token(&app_sign_in(&app, "ana", "password").await);
    let list = p.path("/attendants");
    let form = [("password", TYPED), ("password_confirmation", TYPED)];
    let r = app
        .put(format!("/users/{}/password", p.ana.id))
        .acting_as(&p.owner)
        .from(&list)
        .form(form)
        .await;
    r.assert_redirect_to(&list);
    let page = app
        .get(&list)
        .acting_as(&p.owner)
        .with_cookies_from(&r)
        .await;
    page.assert_inertia().flash("success", "Password changed.");
    assert!(!kept(&r).contains(TYPED) && !page.text().contains(TYPED));

    api_get(&app, "/me", &phone).await.assert_status(401);
    refused(&app, "ana", "password").await;
    let again = token(&app_sign_in(&app, "ana", TYPED).await);
    api_get(&app, "/me", &again).await.assert_ok();
    let entry = last_entry(p.ana.id).await;
    assert_eq!(entry.action, "set_password");
    assert_eq!(entry.data_json(), json!({ "password": "<set>" }));
}

#[laravel::test]
async fn f003_sc007_an_attendant_password_never_leaks(app: Application) {
    let logs = Logs::default();
    let _capture = logs.capture();
    let k = kit().await;
    let p = &k.pos;
    let typed = ["typed-for-dina-1", "typed-for-dina-2", "typed-for-dina-3"];
    let list = p.path("/attendants");
    let mut seen = String::new();
    let send = async |r: TestResponse| {
        let next = app
            .get(&list)
            .acting_as(&p.owner)
            .with_cookies_from(&r)
            .await;
        kept(&r) + &kept(&next)
    };

    // Typed twice wrongly, then added.
    for (password, confirm) in [(typed[0], typed[1]), (typed[0], typed[0])] {
        let form = [
            ("username", "dina"),
            ("password", password),
            ("password_confirmation", confirm),
        ];
        let r = app
            .post(&list)
            .acting_as(&p.owner)
            .from(&list)
            .form(form)
            .await;
        seen += &send(r).await;
    }
    let dina = user("dina").await;
    let path = format!("/users/{}/password", dina.id);
    for (password, confirm) in [(typed[2], ""), (typed[2], typed[2])] {
        let form = [("password", password), ("password_confirmation", confirm)];
        let r = app
            .put(&path)
            .acting_as(&p.owner)
            .from(&list)
            .form(form)
            .await;
        seen += &send(r).await;
    }
    seen += &kept(&sign_in(&app, "dina", typed[2]).await);
    seen += &app_sign_in(&app, "dina", typed[2]).await.text();
    seen += &kept(&app.get("/api/audit").acting_as(&p.owner).await);
    seen += &kept(&app.get("/system").acting_as(&p.owner).await);

    assert!(seen.contains("dina"), "the scan saw nothing");
    seen += &logs.text();
    assert_nowhere(&typed, &seen, &leaks::sql_dump_hex().await);
}
