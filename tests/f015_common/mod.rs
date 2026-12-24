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

/// The content of the example code described as `what`.
pub fn example(what: &str) -> Example {
    let mut codes = examples().codes.into_iter();
    codes
        .find(|code| code.what == what)
        .unwrap_or_else(|| panic!("no example code is described as {what}"))
}

pub const PERSONAL: &str = "personal, hidden name";
pub const BPI: &str = "personal, full name with a letter outside ASCII";
pub const BUSINESS: &str = "business";
pub const SAME_BUSINESS: &str = "a second code of the business account";
pub const NAMELESS: &str = "personal, no name in the code";
pub const UNKNOWN_BANK: &str = "a bank the table does not know";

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

/// The text of a code the server drew as SVG, read back from its picture.
pub fn read_back(svg: &str) -> String {
    let (picture, _) = rendered(svg);
    let bytes = encoded(&picture, ImageFormat::Png);
    app::support::payment_qr::picture::read(&bytes).expect("a code that can be read")
}

/// What an SVG of the server shows, and the size of its edge in units: rectangles on a ground.
pub fn rendered(svg: &str) -> (GrayImage, u32) {
    let numbers = |text: &str| -> Vec<u32> {
        text.split(|c: char| !c.is_ascii_digit())
            .filter_map(|n| n.parse().ok())
            .collect()
    };
    let view = svg.split("viewBox=\"").nth(1).expect("a view box");
    let view = numbers(view.split('"').next().unwrap());
    let mut picture = GrayImage::from_pixel(view[2], view[3], Luma([255]));
    let dark = svg.rsplit(" d=\"").next().expect("the dark modules");
    let mut edge = u32::MAX;
    for part in dark.split('"').next().unwrap().split('M').skip(1) {
        let rect = numbers(part);
        edge = edge.min(rect[0]).min(rect[1]);
        for y in rect[1]..rect[1] + rect[3] {
            for x in rect[0]..rect[0] + rect[2] {
                picture.put_pixel(x, y, Luma([0]));
            }
        }
    }
    (picture, edge)
}
