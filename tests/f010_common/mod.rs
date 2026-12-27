//! The 010 fixture: the 003 shop plus a counted product, a service, and an enrolled phone; and
//! requests to the attendant API as the app sends them.
#![allow(dead_code)]

#[path = "../f003_common/mod.rs"]
pub mod f003;
pub mod tls;

use app::actions::{order_numbers, phone_records};
use app::models::{CatalogueItem, Phone, PhoneSession, Shift, StockEntry, User};
use app::support::now_ms;
use f003::Pos;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};

use serde::Serialize;
use serde_json::{Value, json};

/// The app build every request claims to be.
pub const APP: &str = "13";
pub const PHONE_TOKEN: &str = "phone-token-0123456789abcdefghijklmnopqrstuv";
/// Attendant factory accounts sign in with this.
pub const PASSWORD: &str = "password";

pub struct Kit {
    pub pos: Pos,
    /// Counted in sachets, 24 on hand.
    pub product: CatalogueItem,
    pub service: CatalogueItem,
    pub phone: Phone,
}

pub async fn kit() -> Kit {
    let pos = f003::pos().await;
    let product = CatalogueItem::factory()
        .recycle(&pos.shop)
        .product("sachet")
        .state(|i, _| i.name("Detergent sachet"))
        .priced(1_500, pos.owner.id)
        .create()
        .await
        .unwrap();
    StockEntry::factory()
        .recycle(&pos.shop)
        .recycle(&product)
        .recycle(&pos.owner)
        .opening(24)
        .create()
        .await
        .unwrap();
    let service = CatalogueItem::factory()
        .recycle(&pos.shop)
        .service()
        .state(|i, _| i.name("Shoe cleaning"))
        .priced(25_000, pos.owner.id)
        .create()
        .await
        .unwrap();
    let phone = Phone::factory()
        .recycle(&pos.shop)
        .recycle(&pos.owner)
        .token(PHONE_TOKEN)
        .state(|p, _| p.name("Counter phone"))
        .create()
        .await
        .unwrap();
    Kit {
        pos,
        product,
        service,
        phone,
    }
}

impl Kit {
    /// A live session for `user` on the kit's phone, stored directly; returns its token.
    pub async fn session(&self, user: &User) -> String {
        let token = laravel::str::random(40);
        PhoneSession::factory()
            .recycle(&self.pos.shop)
            .recycle(&self.phone)
            .recycle(user)
            .token(&token)
            .create()
            .await
            .unwrap();
        token
    }
}

/// Redeems `code` as a fresh install would.
pub async fn enrol(app: &Application, code: &str) -> Value {
    app.post("/api/attendant/v1/enrolments")
        .header("x-wattlark-app", APP)
        .json(json!({ "code": code, "app_version": 1 }))
        .await
        .json()
}

/// Signs `username` in on the kit's phone; returns the session token.
pub async fn sign_in(app: &Application, username: &str) -> String {
    let response = app
        .post("/api/attendant/v1/sessions")
        .header("x-wattlark-app", APP)
        .header("x-wattlark-phone", PHONE_TOKEN)
        .json(json!({ "username": username, "password": PASSWORD }))
        .await;
    let body = response.json();
    body["session_token"]
        .as_str()
        .unwrap_or_else(|| panic!("sign-in refused: {body}"))
        .to_owned()
}

pub fn api_get(app: &Application, path: &str, token: &str) -> TestRequest {
    app.get(format!("/api/attendant/v1{path}"))
        .header("x-wattlark-app", APP)
        .token(token)
}

/// Records `data` as the app does while its attendant waits for the answer. The record's key is
/// `submit_key` when `data` has one; a sale or a closing that names no shift is for the open
/// one, and a sale of something to do that names no order number gets the tablet's next.
/// A `name` in `data` goes beside it.
pub async fn record(app: &Application, token: &str, kind: &str, mut data: Value) -> TestResponse {
    let session = PhoneSession::by_token(token).await.unwrap().unwrap();
    let fields = data.as_object_mut().unwrap();
    let key = match fields.remove("submit_key") {
        Some(key) => key.as_str().unwrap().to_owned(),
        None => laravel::str::random(20),
    };
    if ["sale", "shift_close", "payment"].contains(&kind) && !fields.contains_key("shift") {
        let open = Shift::open_in(session.shop_id).await.unwrap();
        let id = open.map_or_else(Uuid::nil, |shift| shift.id);
        fields.insert("shift".to_owned(), json!({ "id": id }));
    }
    if kind == "sale"
        && !fields.contains_key("order_number")
        && to_do(fields.get("lines").unwrap_or(&Value::Null)).await
    {
        let phone = Phone::find_or_fail(session.phone_id).await.unwrap();
        let numbers = order_numbers::give(&phone, now_ms()).await.unwrap();
        fields.insert("order_number".to_owned(), json!(numbers[0]));
    }
    let name = fields.remove("name").unwrap_or_default();
    let seq = match phone_records::known(session.phone_id, &key).await.unwrap() {
        Some(row) => row.seq,
        None => phone_records::last_seq(session.phone_id).await.unwrap() + 1,
    };
    let record = json!({
        "seq": seq, "key": key, "kind": kind, "data": data,
        "sign_in_id": session.sign_in_id, "attendant": session.user_id,
        "made_ms": now_ms(), "time_certain": true, "name": name,
    });
    api_post(
        app,
        "/records",
        token,
        json!({ "attended": true, "records": [record] }),
    )
    .header("x-wattlark-phone", PHONE_TOKEN)
    .await
}

/// Whether `lines` sell a wash, a dry or a tracked service, alone or in a package, which needs an
/// order number.
async fn to_do(lines: &Value) -> bool {
    let lines = || lines.as_array().into_iter().flatten();
    let parts = || lines().filter_map(|l| l["parts"].as_array()).flatten();
    let add_ons = || lines().filter_map(|l| l["add_ons"].as_array()).flatten();
    if lines()
        .chain(parts())
        .chain(add_ons())
        .any(|l| l["tracked"] == true)
    {
        return true;
    }
    let ids = lines()
        .chain(parts())
        .filter_map(|l| l["item_id"].as_str()?.parse::<Uuid>().ok());
    let items = CatalogueItem::query().filter(CatalogueItem::id.is_in(ids));
    let items = items.get().await.unwrap();
    items.iter().any(|i| i.kind.machine().is_some())
}

/// What the server made of a record it stored.
pub async fn stored(app: &Application, token: &str, kind: &str, data: Value) -> Value {
    only(&record(app, token, kind, data).await, "stored")
}

/// The refusal of a record that breaks a rule, which must be `code`.
pub async fn refused(app: &Application, token: &str, kind: &str, data: Value, code: &str) -> Value {
    let body = only(&record(app, token, kind, data).await, "refused");
    assert_eq!(body["code"], code, "{body}");
    body
}

/// The one result of a `200` answer, which must be `result`.
pub fn only(response: &TestResponse, result: &str) -> Value {
    response.assert_ok();
    let body = response.json();
    assert_eq!(body["results"].as_array().unwrap().len(), 1, "{body}");
    assert_eq!(body["results"][0]["result"], result, "{body}");
    body["results"][0]["body"].clone()
}

pub fn api_post(app: &Application, path: &str, token: &str, body: impl Serialize) -> TestRequest {
    app.post(format!("/api/attendant/v1{path}"))
        .header("x-wattlark-app", APP)
        .token(token)
        .json(body)
}
