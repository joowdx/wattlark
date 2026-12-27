//! The attendant API as a tablet on the shop's network calls it.
#![allow(dead_code)]

use app::support::now_ms;
use http_body_util::{BodyExt, Full};
use hyper::body::Bytes;
use hyper::{Method, Request};
use serde_json::{Value, json};

use crate::f013_common::Signed;
use crate::f013_common::f010::{APP, PHONE_TOKEN, tls};
use crate::f017_common::on_file::Running;

/// Posts `body` from the first tablet; `token` is of its attendant.
pub async fn call(server: &Running, path: &str, token: Option<&str>, body: Value) -> (u16, Value) {
    ask(server, PHONE_TOKEN, Method::POST, path, token, body).await
}

/// Asks for `path` on the first tablet.
pub async fn look(server: &Running, path: &str, token: &str) -> (u16, Value) {
    ask(
        server,
        PHONE_TOKEN,
        Method::GET,
        path,
        Some(token),
        Value::Null,
    )
    .await
}

/// What the server tells the tablet that has the token `phone`, where nobody is signed in.
pub async fn contact_of(server: &Running, phone: &str) -> (u16, Value) {
    let asked = json!({ "waiting": 0, "on_screen": true, "sign_in_id": null });
    ask(server, phone, Method::POST, "/contact", None, asked).await
}

/// What it tells the first tablet, where `ana` is signed in.
pub async fn contact(server: &Running, ana: &Signed) -> (u16, Value) {
    let asked = json!({ "waiting": 0, "on_screen": true, "sign_in_id": ana.sign_in });
    call(server, "/contact", Some(&ana.token), asked).await
}

/// The time as the program has it.
pub async fn now(server: &Running) -> i64 {
    server.app.scope(async || now_ms()).await
}

async fn ask(
    server: &Running,
    phone: &str,
    method: Method,
    path: &str,
    token: Option<&str>,
    body: Value,
) -> (u16, Value) {
    let mut request = Request::builder()
        .method(method)
        .uri(format!("/api/attendant/v1{path}"))
        .header("host", server.address.to_string())
        .header("content-type", "application/json")
        .header("accept", "application/json")
        .header("x-wattlark-app", APP)
        .header("x-wattlark-phone", phone);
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
