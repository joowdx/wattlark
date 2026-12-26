//! Photos for the tests of 021, with what a camera writes beside the picture.
#![allow(dead_code)]

use std::io::Cursor;

use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ImageEncoder, ImageFormat, Rgb, RgbImage};

pub const DEVICE: &str = "Wattfone 7";
pub const PLACE: &str = "14.5995N120.9842E";

pub const RED: [u8; 3] = [220, 20, 20];
pub const GREEN: [u8; 3] = [20, 180, 20];
pub const BLUE: [u8; 3] = [20, 20, 220];
pub const YELLOW: [u8; 3] = [230, 220, 20];

/// Red, green / blue, yellow: whichever way it is turned, the corners tell.
pub fn corners(width: u32, height: u32) -> RgbImage {
    RgbImage::from_fn(width, height, |x, y| {
        let rows = [[RED, GREEN], [BLUE, YELLOW]];
        Rgb(rows[(2 * y / height) as usize][(2 * x / width) as usize])
    })
}

/// The heaviest picture there is of its size: every pixel is another colour than the one beside it.
pub fn noise(width: u32, height: u32) -> RgbImage {
    let mut state = 0x9E37_79B9_u32;
    RgbImage::from_fn(width, height, |_, _| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let [red, green, blue, _] = state.to_le_bytes();
        Rgb([red, green, blue])
    })
}

pub fn file(picture: impl Into<DynamicImage>, format: ImageFormat) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    picture.into().write_to(&mut out, format).unwrap();
    out.into_inner()
}

/// A JPEG as a camera writes it: with the device, the place, and how it was held.
pub fn camera_photo(picture: &RgbImage, orientation: u8) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut out, 90);
    encoder
        .set_exif_metadata(camera_notes(orientation))
        .unwrap();
    encoder.encode_image(picture).unwrap();
    out
}

/// A light JPEG, as the tablet sends one.
pub fn light_photo(width: u32, height: u32) -> Vec<u8> {
    file(corners(width, height), ImageFormat::Jpeg)
}

fn camera_notes(orientation: u8) -> Vec<u8> {
    let (device, place) = (format!("{DEVICE}\0"), format!("{PLACE}\0"));
    let texts = 8 + 2 + 3 * 12 + 4;
    let text = |tag: u16, text: &str, at: usize| {
        let mut entry = tag.to_le_bytes().to_vec();
        entry.extend(2_u16.to_le_bytes());
        entry.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
        entry.extend(u32::try_from(at).unwrap().to_le_bytes());
        entry
    };
    let mut notes = b"II*\0\x08\0\0\0\x03\0".to_vec();
    notes.extend(text(0x010E, &place, texts + device.len())); // description
    notes.extend(text(0x0110, &device, texts)); // model
    notes.extend([0x12, 0x01, 3, 0, 1, 0, 0, 0, orientation, 0, 0, 0]);
    notes.extend([0; 4]);
    notes.extend(device.bytes().chain(place.bytes()));
    notes
}
