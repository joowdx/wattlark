//! The 010 fixture: the 003 shop plus a counted product, a service, and an enrolled phone; and
//! requests to the attendant API as the app sends them.
#![allow(dead_code)]

#[path = "../f003_common/mod.rs"]
pub mod f003;
pub mod tls;

use app::models::{CatalogueItem, Phone, PhoneSession, StockEntry, User};
use f003::Pos;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;

use serde::Serialize;
use serde_json::{Value, json};

/// The app build every request claims to be.
pub const APP: &str = "1";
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

pub fn api_post(app: &Application, path: &str, token: &str, body: impl Serialize) -> TestRequest {
    app.post(format!("/api/attendant/v1{path}"))
        .header("x-wattlark-app", APP)
        .token(token)
        .json(body)
}
