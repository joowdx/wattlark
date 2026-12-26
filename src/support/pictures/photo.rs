//! A photo of what a customer left, as light as one from the tablet (021 research R7 to R9).

use image::codecs::jpeg::JpegEncoder;
use image::{ImageFormat, Rgb, RgbImage, Rgba, RgbaImage};

use super::PictureRefusal::{self, NoPhoto, Unreadable};
use super::{Kind, decoded, dimensions, in_turn, smaller};

/// The longest side in pixels and the most bytes of a size.
struct Size {
    side: u32,
    bytes: usize,
}

const LARGE: Size = Size {
    side: 1600,
    bytes: 300 * 1024,
};
const SMALL: Size = Size {
    side: 192,
    bytes: 20 * 1024,
};
const QUALITIES: [u8; 4] = [85, 70, 55, 40];

impl Size {
    /// The photo at the best quality that is light enough, smaller still when none is.
    fn of(&self, photo: RgbaImage) -> Result<Vec<u8>, PictureRefusal> {
        let mut photo = photo;
        loop {
            let flat = on_white(&photo);
            for quality in QUALITIES {
                let mut jpeg = Vec::new();
                JpegEncoder::new_with_quality(&mut jpeg, quality)
                    .encode_image(&flat)
                    .map_err(|_| Unreadable)?;
                if jpeg.len() <= self.bytes {
                    return Ok(jpeg);
                }
            }
            let side = photo.width().max(photo.height()) * 3 / 4;
            photo = smaller(photo, side);
        }
    }
}

/// The light photo of any photo; nothing but its pixels is carried over.
pub async fn light(file: Vec<u8>) -> Result<Vec<u8>, PictureRefusal> {
    in_turn(file, |file| {
        let kind = Kind::of(&file).ok_or(NoPhoto)?;
        LARGE.of(decoded(file, kind)?.light(LARGE.side))
    })
    .await
}

/// The small one for lists, or `None` when `photo` is not a light photo itself.
pub async fn small(photo: Vec<u8>) -> Option<Vec<u8>> {
    if photo.len() > LARGE.bytes {
        return None;
    }
    in_turn(photo, |photo| {
        let kind @ Kind::Raster(ImageFormat::Jpeg) = Kind::of(&photo).ok_or(NoPhoto)? else {
            return Err(NoPhoto);
        };
        let (width, height) = dimensions(&photo, ImageFormat::Jpeg)?;
        if width.max(height) > LARGE.side {
            return Err(NoPhoto);
        }
        SMALL.of(decoded(photo, kind)?.light(SMALL.side))
    })
    .await
    .ok()
}

/// A JPEG has no see-through pixels.
fn on_white(photo: &RgbaImage) -> RgbImage {
    let mut flat = RgbImage::new(photo.width(), photo.height());
    for (flat, Rgba([red, green, blue, opacity])) in flat.pixels_mut().zip(photo.pixels()) {
        let opacity = u32::from(*opacity);
        let over = |colour: u8| ((u32::from(colour) * opacity + 255 * (255 - opacity)) / 255) as u8;
        *flat = Rgb([over(*red), over(*green), over(*blue)]);
    }
    flat
}
