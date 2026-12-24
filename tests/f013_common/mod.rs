//! The 013 fixture: the 010 shop and tablet, sign-ins as the app gets them, and records as it
//! sends them.
#![allow(dead_code)]

#[path = "../f010_common/mod.rs"]
pub mod f010;

use app::models::PhoneSignIn;
use f010::{APP, PASSWORD, PHONE_TOKEN};
use laravel::str::Uuid;
use laravel::testing::prelude::*;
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
