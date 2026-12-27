//! Spec 015: finding the payment code in a picture (research R1). The pictures are drawn here.

use crate::f015_common;

use app::support::payment_qr::{CodeRefusal, picture};
use f015_common::{drawn, encoded, examples, png};
use image::{GrayImage, ImageFormat, Luma, imageops};

fn text() -> String {
    examples().codes.swap_remove(0).content
}

/// A code on a phone's screen: header, code, a line of small print.
fn screenshot(codes: &[&str]) -> GrayImage {
    let mut screen = GrayImage::from_pixel(1080, 2400, Luma([250]));
    for x in 0..1080 {
        for y in 0..180 {
            screen.put_pixel(x, y, Luma([40]));
        }
    }
    for (code, top) in codes.iter().zip([400, 1300]) {
        imageops::overlay(&mut screen, &drawn(code, 12), 150, top);
    }
    screen
}

#[test]
fn png_jpeg_and_webp_are_read() {
    for format in [ImageFormat::Png, ImageFormat::Jpeg, ImageFormat::WebP] {
        let bytes = encoded(&drawn(&text(), 6), format);
        assert_eq!(picture::read(&bytes).unwrap(), text(), "{format:?}");
    }
}

#[test]
fn a_whole_screenshot_is_read() {
    let bytes = encoded(&screenshot(&[&text()]), ImageFormat::Png);
    assert_eq!(picture::read(&bytes).unwrap(), text());
}

#[test]
fn a_turned_picture_is_read() {
    let screen = screenshot(&[&text()]);
    for turned in [
        imageops::rotate90(&screen),
        imageops::rotate180(&screen),
        imageops::rotate270(&screen),
    ] {
        let bytes = encoded(&turned, ImageFormat::Jpeg);
        assert_eq!(picture::read(&bytes).unwrap(), text());
    }
}

#[test]
fn light_on_dark_is_read() {
    let mut screen = screenshot(&[&text()]);
    imageops::invert(&mut screen);
    assert_eq!(
        picture::read(&encoded(&screen, ImageFormat::Png)).unwrap(),
        text()
    );
}

#[test]
fn a_logo_in_the_middle_is_read() {
    let mut code = drawn(&text(), 10);
    let logo = code.width() / 8;
    let start = i64::from((code.width() - logo) / 2);
    let square = GrayImage::from_pixel(logo, logo, Luma([128]));
    imageops::overlay(&mut code, &square, start, start);
    assert_eq!(
        picture::read(&encoded(&code, ImageFormat::Png)).unwrap(),
        text()
    );
}

#[test]
fn f015_sc004_a_picture_without_a_code_is_refused() {
    let empty = encoded(&screenshot(&[]), ImageFormat::Png);
    assert_eq!(picture::read(&empty), Err(CodeRefusal::Unreadable));
}

#[test]
fn f015_sc004_a_picture_with_two_codes_is_refused() {
    let other = examples().codes.swap_remove(1).content;
    let both = encoded(&screenshot(&[&text(), &other]), ImageFormat::Png);
    assert_eq!(picture::read(&both), Err(CodeRefusal::TwoCodes));
}

#[test]
fn f015_sc004_another_file_is_refused() {
    for bytes in [
        &b""[..],
        b"%PDF-1.7 not a picture",
        b"GIF89a\x01\x00\x01\x00",
    ] {
        assert_eq!(picture::read(bytes), Err(CodeRefusal::BadPicture));
    }
    let mut cut = png(&text());
    cut.truncate(cut.len() / 2);
    assert_eq!(picture::read(&cut), Err(CodeRefusal::BadPicture));
}

#[test]
fn f015_sc004_a_picture_that_is_too_large_is_refused() {
    let heavy = vec![0; picture::MAX_BYTES + 1];
    assert_eq!(picture::read(&heavy), Err(CodeRefusal::BadPicture));

    // One colour packs 42 megapixels into a small file.
    let wide = encoded(&GrayImage::new(7000, 6000), ImageFormat::Png);
    assert!(wide.len() < picture::MAX_BYTES);
    assert_eq!(picture::read(&wide), Err(CodeRefusal::BadPicture));
}
