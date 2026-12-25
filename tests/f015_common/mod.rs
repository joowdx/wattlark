//! Made-up payment codes for the tests of spec 015, the same ones the app's tests read
//! (`tests/fixtures/payment_qr.json`), and pictures of them. No real account is in here.

#![allow(dead_code)]

use std::io::Cursor;

use image::{DynamicImage, GrayImage, ImageFormat, Luma};
use qrcode::QrCode;
use resvg::{tiny_skia, usvg};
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

/// The text of a code the server drew as SVG, read back from what it shows: is the middle of each
/// module dark? The reader's own search for a code goes by sharp corners of the eyes, and the
/// shop's look has round ones, which phones find (research R9).
pub fn read_back(svg: &str) -> String {
    let picture = rendered(svg);
    let texts = (21..=177).step_by(4).filter_map(|modules| {
        let place = |n: usize| (RENDERED as usize * (8 * n + 4 + modules) / (10 * modules)) as u32;
        let is_dark = |x, y| picture.get_pixel(place(x), place(y)).0[0] < 140;
        let code = rqrr::Grid::new(rqrr::SimpleGrid::from_func(modules, is_dark));
        code.decode().ok().map(|(_, text)| text)
    });
    texts.last().expect("a code that can be read")
}

/// The same bird as the site's own icon, black (020 US5).
pub fn assert_has_wattlarks_mark(svg: &str) {
    let icon = include_str!("../../public/favicon.svg");
    let shapes: Vec<_> = icon
        .split("d=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect();
    assert_eq!(shapes.len(), 2);
    for shape in shapes {
        assert!(svg.contains(shape), "{shape} is missing");
    }
    assert!(svg.contains("#111111"));
}

/// The side of the pictures of [`rendered`], in pixels.
pub const RENDERED: u32 = 640;

/// What a browser shows of an SVG of the server, in shades of grey.
pub fn rendered(svg: &str) -> GrayImage {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default()).expect("a picture");
    let mut shown = tiny_skia::Pixmap::new(RENDERED, RENDERED).expect("a pixmap");
    let scale = RENDERED as f32 / tree.size().width();
    let scale = tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, scale, &mut shown.as_mut());
    let rgba = image::RgbaImage::from_raw(RENDERED, RENDERED, shown.take()).expect("pixels");
    DynamicImage::ImageRgba8(rgba).to_luma8()
}
