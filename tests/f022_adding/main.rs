//! 022 User Story 2: a meter is added after it was asked again, signed in to and read once, and
//! then with its channels, account and machine together (data-model.md "Rules on save").

#[path = "../f022_common/adding.rs"]
mod adding;
#[path = "../common/mod.rs"]
mod common;

mod machines;
mod refusals;
mod saved;
mod sign_ins;

use serde_json::{Value, json};

const NEW_LOGIN: &str = "second@example.test";
const NEW_PASSWORD: &str = "second-password";
const OWN_PASSWORD: &str = "own-password";

/// The fields of the meter `mac` at the usual address, with `more`.
fn body(mac: &str, more: Value) -> Value {
    let mut body = json!({ "mac": mac, "ip": common::meter_shop::IP });
    let fields = body.as_object_mut().unwrap();
    fields.extend(more.as_object().unwrap().clone());
    body
}
