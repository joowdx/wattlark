//! PNG, JPEG and WebP pictures, measured before they are unpacked (020 research R3).

use std::io::Cursor;

use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageError, ImageFormat, ImageReader};
use moxcms::ColorProfile;

use super::PictureRefusal::{self, TooManyPixels, Unreadable};
use super::decoded::Decoded;

const MAX_PIXELS: u64 = 50_000_000;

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

/// How large a picture is by what its file says; it is not unpacked.
pub(in crate::support) fn dimensions(
    file: &[u8],
    format: ImageFormat,
) -> Result<(u32, u32), PictureRefusal> {
    Ok(measured(file, format)?.dimensions())
}

pub(in crate::support) fn pixels_of(width: u32, height: u32) -> u64 {
    u64::from(width) * u64::from(height)
}

pub(in crate::support) fn within_limit(pixels: u64) -> Result<(), PictureRefusal> {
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
