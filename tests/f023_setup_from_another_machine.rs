//! 023 US1 and US3: setup works the same from every machine, makes one owner, and is then closed;
//! before that, other machines get nothing else.

#[path = "f017_common/on_file.rs"]
mod on_file;

use app::models::{AuditEntry, User};
use app::services::{AuditGate, SetupCode};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use on_file::Computer;
use serde_json::{Value, json};

const CODE: &str = "7K3M-Q2XD";
const WRONG: &str = "AAAA-AAAA";
const USERNAME: &str = "owner";
const PASSWORD: &str = "a-long-enough-pw";
const LAPTOP: [u8; 4] = [192, 168, 1, 20];
const SERVER: [u8; 4] = [127, 0, 0, 1];
const BOTH: [[u8; 4]; 2] = [LAPTOP, SERVER];

fn form(code: &str, confirmation: &str) -> [(&'static str, String); 4] {
    [
        ("setup_code", code.to_owned()),
        ("username", USERNAME.to_owned()),
        ("password", PASSWORD.to_owned()),
        ("password_confirmation", confirmation.to_owned()),
    ]
}

fn body(code: Option<&str>) -> Value {
    let mut body = json!({ "username": USERNAME, "password": PASSWORD });
    if let Some(code) = code {
        body["setup_code"] = code.into();
    }
    body
}

async fn by_api(app: &Application, ip: [u8; 4], code: Option<&str>) -> TestResponse {
    app.post("/api/setup").with_ip(ip).json(body(code)).await
}

async fn owners() -> usize {
    User::query().get().await.unwrap().len()
}

#[laravel::test]
async fn f023_as1_1_an_owner_page_leads_another_machine_to_the_setup_form(app: Application) {
    for path in ["/", "/login", "/system"] {
        let r = app.get(path).with_ip(LAPTOP).await;
        r.assert_redirect_to("/setup");
    }
    app.get("/setup")
        .with_ip(LAPTOP)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Setup");
}

#[laravel::test]
async fn f023_as1_2_the_right_code_makes_the_owner_and_signs_in(app: Application) {
    app.swap(SetupCode::known(CODE));
    app.post("/setup")
        .with_ip(LAPTOP)
        .form(form(CODE, PASSWORD))
        .await
        .assert_redirect_to("/")
        .assert_authenticated();
    let owner = User::query().first().await.unwrap().expect("the owner");
    assert_eq!(owner.username, USERNAME);
}

#[laravel::test]
async fn f023_as1_2_the_api_does_the_same(app: Application) {
    app.swap(SetupCode::known(CODE));
    let r = by_api(&app, LAPTOP, Some(CODE)).await;
    assert_eq!(r.status(), 201, "{}", r.text());
    assert_eq!(r.json()["user"]["username"], USERNAME);
    app.get("/api/me").with_cookies_from(&r).await.assert_ok();
}

#[laravel::test]
async fn f023_as1_3_a_mistake_in_the_form_does_not_use_up_the_code(app: Application) {
    app.swap(SetupCode::known(CODE));
    let mut short = form(CODE, PASSWORD);
    short[1].1 = "ab".into();
    let mistakes = [
        (form(CODE, "another-long-pw"), "password_confirmation"),
        (short, "username"),
    ];
    // More often than wrong codes may be sent.
    for (wrong, field) in mistakes.iter().cycle().take(6) {
        app.post("/setup")
            .with_ip(LAPTOP)
            .from("/setup")
            .form(wrong.clone())
            .follow_redirects()
            .await
            .assert_inertia()
            .component("Setup")
            .has(&format!("errors.{field}"));
    }
    assert_eq!(owners().await, 0);
    app.post("/setup")
        .with_ip(LAPTOP)
        .form(form(CODE, PASSWORD))
        .await
        .assert_redirect_to("/");
}

#[laravel::test]
async fn f023_as1_4_the_server_machine_gets_the_same_answers(app: Application) {
    app.swap(SetupCode::known(CODE));
    let mut answers = Vec::new();
    for ip in BOTH {
        let page = app.get("/setup").with_ip(ip).await;
        let page = page.assert_inertia();
        page.component("Setup").missing("loopback");
        let refused = by_api(&app, ip, Some(WRONG)).await;
        answers.push((refused.status(), refused.json()));
    }
    assert_eq!(answers[0], answers[1]);
    by_api(&app, SERVER, Some(CODE)).await.assert_status(201);
}

#[laravel::test]
async fn f023_sc004_without_the_right_code_no_machine_makes_an_account(app: Application) {
    app.swap(SetupCode::known(CODE));
    for ip in BOTH {
        for code in [None, Some(""), Some(WRONG)] {
            by_api(&app, ip, code).await.assert_status(403);
        }
    }
    assert_eq!(owners().await, 0);
}

#[laravel::test]
async fn a_broken_history_refuses_setup_from_another_machine_too(app: Application) {
    app.swap(SetupCode::known(CODE));
    app.swap(AuditGate::new(false));
    let r = by_api(&app, LAPTOP, Some(CODE)).await;
    r.assert_status(503);
    assert_eq!(r.json()["error"], "audit_broken");
    assert_eq!(owners().await, 0);
}

#[laravel::test]
async fn f023_as3_1_with_an_owner_the_setup_page_leads_to_sign_in(app: Application) {
    User::factory().create().await.unwrap();
    for ip in BOTH {
        let r = app.get("/setup").with_ip(ip).await;
        r.assert_redirect_to("/login");
    }
}

/// AS3-2 and SC-003, with every kind of code and from both machines.
#[laravel::test]
async fn f023_as3_2_with_an_owner_every_setup_request_is_refused(app: Application) {
    closed_for_good(&app).await;
}

#[laravel::test]
async fn f023_sc003_nothing_changes_after_setup(app: Application) {
    app.swap(SetupCode::known(CODE));
    by_api(&app, LAPTOP, Some(CODE)).await.assert_status(201);
    closed_for_good(&app).await;
}

async fn closed_for_good(app: &Application) {
    app.swap(SetupCode::known(CODE));
    if owners().await == 0 {
        User::factory().create().await.unwrap();
    }
    let owner = User::query().first().await.unwrap().unwrap();
    let history = AuditEntry::query().get().await.unwrap().len();
    for ip in BOTH {
        for code in [None, Some(WRONG), Some(CODE)] {
            let r = by_api(app, ip, code).await;
            r.assert_status(409);
            assert_eq!(r.json()["error"], "already_set_up");
        }
    }
    let after = User::query().get().await.unwrap();
    assert_eq!(after.len(), 1);
    assert_eq!(
        (&after[0].username, &after[0].password),
        (&owner.username, &owner.password)
    );
    assert_eq!(AuditEntry::query().get().await.unwrap().len(), history);
}

#[laravel::test]
async fn f023_as3_3_who_sends_the_form_too_late_learns_why(app: Application) {
    app.swap(SetupCode::known(CODE));
    by_api(&app, SERVER, Some(CODE)).await.assert_status(201);
    app.post("/setup")
        .with_ip(LAPTOP)
        .from("/setup")
        .form(form(CODE, PASSWORD))
        .follow_redirects()
        .await
        .assert_guest()
        .assert_inertia()
        .component("Login")
        .equals(
            "errors._form",
            "The owner is already set up. Sign in instead.",
        );
}

/// On a real database file: the tests' own database takes one request at a time.
#[tokio::test(flavor = "multi_thread")]
async fn f023_sc002_of_twenty_at_once_one_becomes_the_owner() {
    let computer = Computer::new();
    let app = computer.app();
    app.swap(SetupCode::known(CODE));
    let requests = (1..=20u8).map(|n| {
        let app = app.clone();
        async move { by_api(&app, [192, 168, 1, n], Some(CODE)).await }
    });
    let answers = futures::future::join_all(requests).await;
    let made = answers.iter().filter(|r| r.status() == 201).count();
    let late = answers
        .iter()
        .filter(|r| r.status() == 409 && r.json()["error"] == "already_set_up")
        .count();
    assert_eq!((made, late), (1, 19));
    app.scope(async || {
        assert_eq!(owners().await, 1);
        assert_eq!(AuditEntry::query().get().await.unwrap().len(), 1);
    })
    .await;
}

/// FR-005: a route added later is asked too.
#[laravel::test]
async fn f023_as3_4_before_there_is_an_owner_other_machines_get_only_setup(app: Application) {
    let mut asked = 0;
    let mut answered = Vec::new();
    for route in app.routes().iter() {
        if route.uri.ends_with("/setup") {
            continue;
        }
        let path = filled_in(&route.uri);
        for method in &route.methods {
            let request = match method.to_string().as_str() {
                "GET" => app.get(&path),
                "POST" => app.post(&path),
                "PUT" => app.put(&path),
                "PATCH" => app.patch(&path),
                "DELETE" => app.delete(&path),
                _ => continue,
            };
            let r = request.with_ip(LAPTOP).await;
            let status = r.status().as_u16();
            let answer = r.text();
            let harmless = match route.uri.as_str() {
                "/up" | "/api/health" => status == 200 && !answer.contains("shop"),
                // Nobody is signed in: it says so with nothing.
                "/api/logout" => status == 204 && answer.is_empty(),
                _ => {
                    (400..500).contains(&status)
                        || r.header("location")
                            .is_some_and(|to| to.ends_with("/setup"))
                }
            };
            if !harmless {
                answered.push(format!("{method} {path}: {status} {answer}"));
            }
            asked += 1;
        }
    }
    assert!(answered.is_empty(), "{answered:#?}");
    assert!(asked > 100, "only {asked} routes asked");
}

/// `uri` with an ID that nothing has in place of each `{part}`.
fn filled_in(uri: &str) -> String {
    let id = "0197f0c0-0000-7000-8000-000000000000";
    uri.split('/')
        .map(|part| if part.starts_with('{') { id } else { part })
        .collect::<Vec<_>>()
        .join("/")
}
