//! Made-up payment codes for the tests of spec 015, the same ones the app's tests read
//! (`tests/fixtures/payment_qr.json`), and pictures of them. No real account is in here.

#![allow(dead_code)]

use std::io::Cursor;

use image::{DynamicImage, GrayImage, ImageFormat, Luma};
use qrcode::QrCode;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Examples {
    pub codes: Vec<Example>,
    pub refused: Vec<Refused>,
}

#[derive(Deserialize)]
pub struct Example {
    pub what: String,
    pub content: String,
    pub kind: String,
    pub bank_id: String,
    pub suggested_name: Option<String>,
    pub account: String,
    pub account_end: String,
    pub account_name: Option<String>,
    /// The text with an amount in it, by the amount in centavos.
    pub with_amount: std::collections::BTreeMap<String, String>,
}

#[derive(Deserialize)]
pub struct Refused {
    pub reason: String,
    pub what: String,
    pub content: String,
}

pub fn examples() -> Examples {
    serde_json::from_str(include_str!("../fixtures/payment_qr.json")).expect("read the examples")
}

/// `text` as a black and white code, `module` pixels to a module, with its quiet zone.
pub fn drawn(text: &str, module: u32) -> GrayImage {
    let code = QrCode::new(text.as_bytes()).expect("a text that fits a code");
    let width = code.width() as u32;
    let dark = code.to_colors();
    GrayImage::from_fn((width + 8) * module, (width + 8) * module, |x, y| {
        let (col, row) = (x / module, y / module);
        let inside = (4..width + 4).contains(&col) && (4..width + 4).contains(&row);
        let is_dark = inside && dark[((row - 4) * width + col - 4) as usize] == qrcode::Color::Dark;
        Luma([if is_dark { 0 } else { 255 }])
    })
}

pub fn encoded(picture: &GrayImage, format: ImageFormat) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    DynamicImage::ImageRgb8(DynamicImage::ImageLuma8(picture.clone()).to_rgb8())
        .write_to(&mut bytes, format)
        .expect("encode a picture");
    bytes.into_inner()
}

/// A PNG picture of `text`.
pub fn png(text: &str) -> Vec<u8> {
    encoded(&drawn(text, 6), ImageFormat::Png)
}
