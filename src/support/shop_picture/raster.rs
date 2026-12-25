//! PNG, JPEG and WebP pictures, and what every picture goes through on its way to the light WebP
//! that is kept: made small, in sRGB, upright (020 research R2 and R3).

use std::io::Cursor;

use image::metadata::Orientation;
use image::{
    DynamicImage, GenericImageView, ImageDecoder, ImageError, ImageFormat, ImageReader, Rgba,
    Rgba32FImage, RgbaImage, imageops::FilterType,
};
use moxcms::{ColorProfile, DataColorSpace, Layout, TransformOptions};
use webp::{Encoder, PixelLayout};

use super::PictureRefusal::{self, TooManyPixels, Unreadable};

/// The largest place an icon has is 96 points, at three dots a point.
pub(super) const LONGEST_SIDE: u32 = 288;
const MAX_WEBP_BYTES: usize = 100 * 1024;
const MAX_PIXELS: u64 = 50_000_000;

/// A picture as its file holds it, with what is still to be done to it.
pub(super) struct Decoded {
    pub pixels: DynamicImage,
    pub profile: Option<ColorProfile>,
    /// Done one after another.
    pub turns: Vec<Orientation>,
}

pub(super) fn decoded(file: &[u8], format: ImageFormat) -> Result<Decoded, PictureRefusal> {
    if format == ImageFormat::Jpeg && !is_whole_jpeg(file) {
        return Err(Unreadable);
    }
    let mut decoder = measured(file, format)?;
    let profile = decoder.icc_profile().ok().flatten();
    let turn = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    Ok(Decoded {
        pixels: DynamicImage::from_decoder(decoder).map_err(|_| Unreadable)?,
        profile: profile.and_then(|icc| ColorProfile::new_from_slice(&icc).ok()),
        turns: vec![turn],
    })
}

/// The decoder of a picture that is small enough to unpack; nothing of it is unpacked yet.
fn measured(file: &[u8], format: ImageFormat) -> Result<impl ImageDecoder, PictureRefusal> {
    let decoder = ImageReader::with_format(Cursor::new(file), format)
        .into_decoder()
        .map_err(|error| match error {
            ImageError::Limits(_) => TooManyPixels,
            _ => Unreadable,
        })?;
    let (width, height) = decoder.dimensions();
    let frame = (format == ImageFormat::WebP)
        .then(|| webp_frame(file))
        .flatten();
    within_limit(pixels_of(width, height).max(frame.unwrap_or(0)))?;
    Ok(decoder)
}

/// The size of the first frame by its own word: the decoder compares it with that of the whole
/// picture only once it has unpacked it.
fn webp_frame(file: &[u8]) -> Option<u64> {
    let mut rest = file.get(12..)?;
    loop {
        let (&[a, b, c, d, size @ ..], body) = rest.split_first_chunk::<8>()?;
        match &[a, b, c, d] {
            b"VP8 " => {
                let &[a, b, c, d] = body.get(6..)?.first_chunk()?;
                let side = |bytes| u32::from(u16::from_le_bytes(bytes) & 0x3FFF);
                return Some(pixels_of(side([a, b]), side([c, d])));
            }
            b"ANMF" => rest = body.get(16..)?,
            _ => {
                let size = usize::try_from(u32::from_le_bytes(size)).ok()?;
                rest = body.get(size.checked_next_multiple_of(2)?..)?;
            }
        }
    }
}

/// How many pixels a picture unpacks to, by what its file says.
pub(super) fn pixels_in(file: &[u8], format: ImageFormat) -> Result<u64, PictureRefusal> {
    let (width, height) = measured(file, format)?.dimensions();
    Ok(pixels_of(width, height))
}

pub(super) fn pixels_of(width: u32, height: u32) -> u64 {
    u64::from(width) * u64::from(height)
}

pub(super) fn within_limit(pixels: u64) -> Result<(), PictureRefusal> {
    if pixels > MAX_PIXELS {
        return Err(TooManyPixels);
    }
    Ok(())
}

/// The decoder fills what is missing of a cut JPEG with grey, so its end is looked for here: past
/// the segments, whose own small previews have an end too, and past every scan.
fn is_whole_jpeg(file: &[u8]) -> bool {
    let mut at = 2;
    while let Some(&[0xFF, marker]) = file.get(at..at + 2) {
        match marker {
            0xD9 => return true,
            0xFF => at += 1,
            0x00 | 0x01 | 0xD0..=0xD8 => at += 2,
            _ => {
                let Some(&[high, low]) = file.get(at + 2..at + 4) else {
                    return false;
                };
                at += 2 + usize::from(u16::from_be_bytes([high, low]));
            }
        }
        let Some(next) = file
            .get(at..)
            .and_then(|rest| rest.iter().position(|b| *b == 0xFF))
        else {
            return false;
        };
        at += next;
    }
    false
}

/// The light WebP of a picture.
pub(super) fn light(picture: Decoded) -> Result<Vec<u8>, PictureRefusal> {
    let grey = !picture.pixels.color().has_color();
    let mut pixels = fitted(picture.pixels, LONGEST_SIDE);
    if let Some(profile) = picture.profile {
        to_srgb(&mut pixels, &profile, grey);
    }
    let mut upright = DynamicImage::ImageRgba32F(pixels);
    for turn in picture.turns {
        upright.apply_orientation(turn);
    }
    encoded(upright.into_rgba8())
}

/// The whole picture with no side over `longest`, never larger than it was. Colours are weighed by
/// their opacity meanwhile, or the hidden colour of see-through pixels would bleed into the edges.
fn fitted(mut picture: DynamicImage, longest: u32) -> Rgba32FImage {
    let (width, height) = picture.dimensions();
    let side = width.max(height);
    if side <= longest {
        return picture.into_rgba32f();
    }
    let scaled = |length: u32| {
        let scaled = (f64::from(length) * f64::from(longest) / f64::from(side)).round();
        (scaled as u32).max(1)
    };
    weigh_by_opacity(&mut picture);
    let mut small = picture
        .resize_exact(scaled(width), scaled(height), FilterType::CatmullRom)
        .into_rgba32f();
    for Rgba([red, green, blue, opacity]) in small.pixels_mut() {
        for colour in [red, green, blue] {
            *colour = if *opacity > 0.0 {
                (*colour / *opacity).clamp(0.0, 1.0)
            } else {
                0.0
            };
        }
    }
    small
}

fn weigh_by_opacity(picture: &mut DynamicImage) {
    match picture {
        DynamicImage::ImageLumaA8(pixels) => weigh(pixels, 2, u8::MAX),
        DynamicImage::ImageRgba8(pixels) => weigh(pixels, 4, u8::MAX),
        DynamicImage::ImageLumaA16(pixels) => weigh(pixels, 2, u16::MAX),
        DynamicImage::ImageRgba16(pixels) => weigh(pixels, 4, u16::MAX),
        _ => {}
    }
}

fn weigh<S>(samples: &mut [S], channels: usize, opaque: S)
where
    S: Copy + PartialEq + Into<u32> + TryFrom<u32>,
{
    let full = opaque.into();
    for pixel in samples.chunks_exact_mut(channels) {
        let Some((opacity, colours)) = pixel.split_last_mut() else {
            continue;
        };
        if *opacity == opaque {
            continue;
        }
        let opacity = (*opacity).into();
        for colour in colours {
            let weighed = ((*colour).into() * opacity + full / 2) / full;
            *colour = S::try_from(weighed).unwrap_or(*colour);
        }
    }
}

/// A profile that does not fit the picture, or that cannot be used, is passed over, as browsers do.
fn to_srgb(pixels: &mut Rgba32FImage, profile: &ColorProfile, grey: bool) {
    let (layout, from) = match profile.color_space {
        DataColorSpace::Rgb => (Layout::Rgba, pixels.to_vec()),
        DataColorSpace::Gray if grey => {
            let shades = pixels.pixels().flat_map(|shade| [shade[0], shade[3]]);
            (Layout::GrayAlpha, shades.collect())
        }
        _ => return,
    };
    let srgb = ColorProfile::new_srgb();
    let options = TransformOptions::default();
    let mut converted = vec![0.0; pixels.len()];
    let done = profile
        .create_transform_f32(layout, &srgb, Layout::Rgba, options)
        .and_then(|transform| transform.transform(&from, &mut converted));
    if done.is_ok() {
        pixels.copy_from_slice(&converted);
    }
}

/// Without loss or at quality 90, whichever is smaller; coarser only when that is over the limit.
pub(super) fn encoded(picture: RgbaImage) -> Result<Vec<u8>, PictureRefusal> {
    let exact = webp(&picture, true, 100.0)?;
    let fine = webp(&picture, false, 90.0)?;
    let best = if exact.len() <= fine.len() {
        exact
    } else {
        fine
    };
    if best.len() <= MAX_WEBP_BYTES {
        return Ok(best);
    }
    let coarse = webp(&picture, false, 60.0)?;
    if coarse.len() <= MAX_WEBP_BYTES {
        return Ok(coarse);
    }
    let half = fitted(DynamicImage::ImageRgba8(picture), LONGEST_SIDE / 2);
    webp(&DynamicImage::ImageRgba32F(half).into_rgba8(), false, 60.0)
}

fn webp(picture: &RgbaImage, exact: bool, quality: f32) -> Result<Vec<u8>, PictureRefusal> {
    Encoder::new(
        picture,
        PixelLayout::Rgba,
        picture.width(),
        picture.height(),
    )
    .encode_simple(exact, quality)
    .map(|bytes| bytes.to_vec())
    .map_err(|_| Unreadable)
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use image::GrayImage;

    use super::*;

    #[test]
    fn f020_sc006_51_megapixels_in_a_small_file_are_refused_in_under_100_ms() {
        let mut file = Cursor::new(Vec::new());
        let picture = GrayImage::new(8_500, 6_000);
        picture.write_to(&mut file, ImageFormat::Png).unwrap();
        let start = Instant::now();
        let refusal = decoded(file.get_ref(), ImageFormat::Png).err();
        let took = start.elapsed();
        assert_eq!(refusal, Some(TooManyPixels));
        assert!(took < Duration::from_millis(100), "{took:?}");
    }
}
