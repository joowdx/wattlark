//! Photos of receipts for the tests of spec 015: made-up pictures, and sales that carry one.

#![allow(dead_code)]

use std::io::Cursor;

use app::models::{PaymentMethodVersion, Sale};
use image::{ImageFormat, RgbImage};
use laravel::http::client::Attachment;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::f013_common::f010::{APP, Kit};
use crate::f013_common::{Signed, by_method, key, sachets};

pub const NUMBER: &str = "0012345678901";

/// A JPEG picture in one `shade`: another shade is another photo.
pub fn photo(shade: u8) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    RgbImage::from_pixel(32, 48, image::Rgb([shade; 3]))
        .write_to(&mut bytes, ImageFormat::Jpeg)
        .unwrap();
    bytes.into_inner()
}

pub fn sha(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// Two sachets (₱30.00) in the shift of record 1, paid by `method`, the number read from `photo`.
pub fn read_from(kit: &Kit, method: &PaymentMethodVersion, photo: &[u8]) -> Value {
    let mut sale = sachets(kit, 1);
    by_method(&mut sale, method, NUMBER);
    sale["reference"]["source"] = json!("read");
    sale["photo"] = json!({ "sha256": sha(photo), "amount_minor": 3_000 });
    sale
}

/// Record 2 of the tablet, one minute after its shift's: a sale by GCash with `photo`.
pub fn sale_record(kit: &Kit, ana: &Signed, from: i64, photo: &[u8]) -> Value {
    let made_ms = from + crate::f013_common::MINUTE;
    ana.record(2, "sale", made_ms, read_from(kit, &kit.pos.gcash, photo))
}

/// Delivers `photo` of the sale of record `seq` from the tablet with `token`, nobody signed in.
pub fn deliver(app: &Application, token: &str, seq: i64, photo: &[u8]) -> TestRequest {
    app.post("/api/attendant/v1/receipt-photos")
        .header("x-wattlark-app", APP)
        .header("x-wattlark-phone", token)
        .form([("key", key(seq))])
        .attach(
            "photo",
            Attachment::from_data(photo.to_vec(), "receipt.jpg"),
        )
}

pub fn address(sale: &Sale) -> String {
    format!("/sales/{}/photo", sale.id)
}

/// Where the tablet reads what the owner reads at `address`.
pub fn app_address(sale: &Sale) -> String {
    format!("/sales/{}/receipt-photo", sale.id)
}
