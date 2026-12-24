//! Finding the one code in a picture: a photo, or a screenshot of a bank's app.

use std::io::Cursor;

use image::{DynamicImage, GrayImage, ImageDecoder, ImageReader, Luma};
use rqrr::PreparedImage;

use super::CodeRefusal;

pub const MAX_BYTES: usize = 8 * 1024 * 1024;
const MAX_PIXELS: u64 = 40_000_000;

/// The text of the code in a PNG, JPEG or WebP picture. A code drawn light on dark is found in the
/// second try, with the colours swapped.
pub fn read(bytes: &[u8]) -> Result<String, CodeRefusal> {
    let mut picture = decode(bytes).ok_or(CodeRefusal::BadPicture)?;
    let mut texts = texts(&picture);
    if texts.is_empty() {
        image::imageops::invert(&mut picture);
        texts = self::texts(&picture);
    }
    match texts.len() {
        0 => Err(CodeRefusal::Unreadable),
        1 => Ok(texts.remove(0)),
        _ => Err(CodeRefusal::TwoCodes),
    }
}

fn decode(bytes: &[u8]) -> Option<GrayImage> {
    if bytes.len() > MAX_BYTES {
        return None;
    }
    let reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let decoder = reader.into_decoder().ok()?;
    let (width, height) = decoder.dimensions();
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return None;
    }
    Some(on_white(&DynamicImage::from_decoder(decoder).ok()?))
}

/// Shades of grey, with what is see-through on white paper.
fn on_white(picture: &DynamicImage) -> GrayImage {
    let shades = picture.to_luma_alpha8();
    GrayImage::from_fn(shades.width(), shades.height(), |x, y| {
        let [shade, alpha] = shades.get_pixel(x, y).0.map(u16::from);
        let on_paper = (shade * alpha + 255 * (255 - alpha)) / 255;
        Luma([u8::try_from(on_paper).unwrap_or(u8::MAX)])
    })
}

fn texts(picture: &GrayImage) -> Vec<String> {
    let (width, height) = picture.dimensions();
    let mut prepared =
        PreparedImage::prepare_from_greyscale(width as usize, height as usize, |x, y| {
            picture.get_pixel(x as u32, y as u32).0[0]
        });
    prepared
        .detect_grids()
        .iter()
        .filter_map(|grid| grid.decode().ok())
        .map(|(_, text)| text)
        .collect()
}
