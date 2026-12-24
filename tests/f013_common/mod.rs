//! The 013 fixture: the 010 shop and tablet, sign-ins as the app gets them, and records as it
//! sends them.
#![allow(dead_code)]

#[path = "../f010_common/mod.rs"]
pub mod f010;

use app::models::PhoneSignIn;
use f010::{APP, PASSWORD, PHONE_TOKEN};
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use serde_json::{Value, json};

/// What the app keeps of a password sign-in.
#[derive(Clone, Debug)]
pub struct Signed {
    pub token: String,
    pub sign_in: Uuid,
    pub key: String,
    pub user: Uuid,
}

/// Signs `username` in on the kit's tablet.
pub async fn sign_in(app: &Application, username: &str) -> Signed {
    let response = app
        .post("/api/attendant/v1/sessions")
        .header("x-wattlark-app", APP)
        .header("x-wattlark-phone", PHONE_TOKEN)
        .json(json!({ "username": username, "password": PASSWORD }))
        .await;
    response.assert_status(201);
    let body = response.json();
    let text = |at: &Value| {
        at.as_str()
            .unwrap_or_else(|| panic!("missing in {body}"))
            .to_owned()
    };
    Signed {
        token: text(&body["session_token"]),
        sign_in: text(&body["sign_in_id"]).parse().unwrap(),
        key: text(&body["sign_in_key"]),
        user: text(&body["user"]["id"]).parse().unwrap(),
    }
}

pub async fn stored_sign_in(id: Uuid) -> PhoneSignIn {
    PhoneSignIn::find_or_fail(id).await.unwrap()
}

impl Signed {
    /// A record of this attendant as the app writes it down, made at `made_ms`.
    pub fn record(&self, seq: i64, kind: &str, made_ms: i64, data: Value) -> Value {
        json!({
            "seq": seq,
            "key": key(seq),
            "kind": kind,
            "sign_in_id": self.sign_in,
            "attendant": self.user,
            "made_ms": made_ms,
            "time_certain": true,
            "data": data,
        })
    }
}

/// The key of the tablet's record `seq`.
pub fn key(seq: i64) -> String {
    format!("record-key-{seq:08}")
}

/// Sends records that waited, with nobody signed in.
pub fn send(app: &Application, records: &[Value]) -> TestRequest {
    app.post("/api/attendant/v1/records")
        .header("x-wattlark-app", APP)
        .header("x-wattlark-phone", PHONE_TOKEN)
        .json(json!({ "attended": false, "records": records }))
}

/// Sends one record while its attendant waits for the answer.
pub fn ask(app: &Application, token: &str, record: &Value) -> TestRequest {
    app.post("/api/attendant/v1/records")
        .header("x-wattlark-app", APP)
        .header("x-wattlark-phone", PHONE_TOKEN)
        .token(token)
        .json(json!({ "attended": true, "records": [record] }))
}

/// The one result of a `200` answer, which must be `result`.
pub fn only(response: &TestResponse, result: &str) -> Value {
    response.assert_ok();
    let body = response.json();
    assert_eq!(body["results"].as_array().unwrap().len(), 1, "{body}");
    assert_eq!(body["results"][0]["result"], result, "{body}");
    body["results"][0]["body"].clone()
}

/// Asks the server how things stand, as the app does every few seconds.
pub fn contact(
    app: &Application,
    on_screen: bool,
    waiting: i64,
    sign_in: Option<Uuid>,
) -> TestRequest {
    app.post("/api/attendant/v1/contact")
        .header("x-wattlark-app", APP)
        .header("x-wattlark-phone", PHONE_TOKEN)
        .json(json!({ "waiting": waiting, "on_screen": on_screen, "sign_in_id": sign_in }))
}
