//! The 013 fixture: the 010 shop and tablet, sign-ins as the app gets them, and records as it
//! sends them.
#![allow(dead_code)]

#[path = "../f010_common/mod.rs"]
pub mod f010;

use app::actions::places::Place;
use app::actions::sale_payments::NewPayment;
use app::actions::sales::{self, NewLine, NewSale};
use app::actions::{Made, order_numbers, shift_closings};
use app::models::{PaymentMethodVersion, Phone, PhoneSignIn, Sale, Shift};
use app::support::{Money, now_ms};
#[allow(unused_imports)]
pub use f010::only;
use f010::{APP, Kit, PASSWORD, PHONE_TOKEN};
use laravel::str::Uuid;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

pub const MINUTE: i64 = 60_000;
pub const SECOND_TOKEN: &str = "second-token-0123456789abcdefghijklmnopqrstu";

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
    sign_in_on(app, PHONE_TOKEN, username).await
}

/// Signs `username` in on the tablet with `token`, which then gets its order numbers: 1 to 200 on
/// the first tablet of the shop.
pub async fn sign_in_on(app: &Application, token: &str, username: &str) -> Signed {
    let response = app
        .post("/api/attendant/v1/sessions")
        .header("x-wattlark-app", APP)
        .header("x-wattlark-phone", token)
        .json(json!({ "username": username, "password": PASSWORD }))
        .await;
    response.assert_status(201);
    let phone = Phone::by_token(token).await.unwrap().unwrap();
    order_numbers::give(&phone, now_ms()).await.unwrap();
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
    send_from(app, PHONE_TOKEN, records)
}

/// Sends records that waited on the tablet with `token`.
pub fn send_from(app: &Application, token: &str, records: &[Value]) -> TestRequest {
    app.post("/api/attendant/v1/records")
        .header("x-wattlark-app", APP)
        .header("x-wattlark-phone", token)
        .json(json!({ "attended": false, "records": records }))
}

/// Sends one record while its attendant waits for the answer.
pub fn ask(app: &Application, token: &str, record: &Value) -> TestRequest {
    ask_from(app, PHONE_TOKEN, token, record)
}

/// [`ask`] on the tablet with the token `phone`.
pub fn ask_from(app: &Application, phone: &str, token: &str, record: &Value) -> TestRequest {
    app.post("/api/attendant/v1/records")
        .header("x-wattlark-app", APP)
        .header("x-wattlark-phone", phone)
        .token(token)
        .json(json!({ "attended": true, "records": [record] }))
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

pub fn opening() -> Value {
    json!({ "opening_float_minor": 50_000 })
}

/// Two sachets, 3,000 in cash, in the shift of record `shift`.
pub fn sachets(kit: &Kit, shift: i64) -> Value {
    json!({
        "shift": { "key": key(shift) },
        "payment": "cash",
        "lines": [{ "item_id": kit.product.id, "quantity": 2,
                    "shown_minor": 1_500 }],
    })
}

/// `sale` paid by the shop's `GCash` instead of in cash.
pub fn by_gcash(kit: &Kit, sale: &mut Value, number: &str) {
    by_method(sale, &kit.pos.gcash, number);
}

/// `sale` paid by `method`, with a typed reference.
pub fn by_method(sale: &mut Value, method: &PaymentMethodVersion, number: &str) {
    sale["payment"] = json!("method");
    sale["version_id"] = json!(method.id);
    sale["reference"] = json!({ "number": number, "source": "typed" });
}

pub fn closing(shift: i64) -> Value {
    counted(shift, 53_000)
}

/// The closing of the shift of record `shift` with `minor` in the drawer.
pub fn counted(shift: i64, minor: i64) -> Value {
    json!({ "shift": { "key": key(shift) }, "counted_minor": minor })
}

pub fn void_of(sale: i64) -> Value {
    json!({ "sale": { "key": key(sale) }, "reason": "Wrong item" })
}

pub fn stock_in(kit: &Kit) -> Value {
    json!({ "type": "stock_in", "lines": [{ "item_id": kit.product.id, "quantity": 5 }] })
}

/// Sends `records`; what became of each: `stored`, or why it is held.
pub async fn outcomes(app: &Application, records: &[Value]) -> Vec<String> {
    outcomes_from(app, PHONE_TOKEN, records).await
}

/// [`outcomes`] of the tablet with `token`.
pub async fn outcomes_from(app: &Application, token: &str, records: &[Value]) -> Vec<String> {
    let answer = send_from(app, token, records).await;
    answer.assert_ok();
    let body = answer.json();
    let results = body["results"].as_array().unwrap().iter();
    results
        .map(|r| match r["result"].as_str().unwrap() {
            "held" => r["body"]["reason"].as_str().unwrap().to_owned(),
            other => other.to_owned(),
        })
        .collect()
}

/// An hour with ana's sign-in at its start; the times are of its last 40 minutes.
pub async fn hour(app: &Application) -> (Kit, Signed, i64) {
    let kit = f010::kit().await;
    let ana = sign_in(app, "ana").await;
    app.travel(60.minutes());
    (kit, ana, now_ms() - 40 * MINUTE)
}

/// [`hour`] at a shop with two tablets, `username` signed in on the second.
pub async fn hour_of_two(app: &Application, username: &str) -> (Kit, Signed, Signed, i64) {
    let kit = f010::kit().await;
    second_tablet(&kit).await;
    let ana = sign_in(app, "ana").await;
    let other = sign_in_on(app, SECOND_TOKEN, username).await;
    app.travel(60.minutes());
    (kit, ana, other, now_ms() - 40 * MINUTE)
}

/// A second tablet of the shop, with [`SECOND_TOKEN`]. Its records need numbers of their own: a
/// record's key is taken from its number.
pub async fn second_tablet(kit: &Kit) -> Phone {
    Phone::factory()
        .recycle(&kit.pos.shop)
        .recycle(&kit.pos.owner)
        .token(SECOND_TOKEN)
        .state(|p, _| p.name("Back tablet"))
        .create()
        .await
        .unwrap()
}

/// The owner sells one sachet, 1,500 in cash, now: into `shown`, the open shift, or into none.
pub async fn owner_sells(kit: &Kit, shown: Option<&Shift>) -> Sale {
    let sachet = NewLine {
        item_id: kit.product.id,
        quantity: 1,
        shown_minor: 1_500,
        parts: Vec::new(),
        asked: None,
        taken: Default::default(),
        add_ons: Vec::new(),
    };
    owner_sells_line(kit, shown, sachet).await
}

pub async fn owner_sells_line(kit: &Kit, shown: Option<&Shift>, line: NewLine) -> Sale {
    let place = Place::Shown {
        shop: kit.pos.shop.id,
        shift: shown.map(|s| s.id),
    };
    let new = NewSale {
        submit_key: laravel::str::random(32),
        payment: NewPayment::Cash,
        lines: vec![line],
        order_number: None,
        name: None,
    };
    let made = Made::now();
    sales::record(&kit.pos.owner, place, new, None, &made)
        .await
        .unwrap()
}

/// The owner closes `shift` on the web now.
pub async fn owner_closes(kit: &Kit, shift: &Shift, minor: i64) -> Shift {
    let made = Made::now();
    shift_closings::close(&kit.pos.owner, shift, Money(minor), None, &made)
        .await
        .unwrap()
}

/// The shift that the tablet's record `seq` opened.
pub async fn shift_of(seq: i64) -> Shift {
    Shift::query()
        .filter(Shift::opened_key.eq(key(seq)))
        .first_or_fail()
        .await
        .unwrap()
}
