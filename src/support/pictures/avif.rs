//! AVIF pictures: the decoder gives only the pixels, so their size, how they are turned and their
//! colours are read here from the boxes of the file (020 research R3).

use std::iter::from_fn;

use avif_decode::{Decoder, Image};
use avif_parse::{AV1Metadata, AvifData, read_avif};
use image::metadata::Orientation;
use image::{DynamicImage, GrayImage, ImageBuffer, Luma, Rgb, RgbImage, Rgba, RgbaImage};
use moxcms::{
    CicpColorPrimaries, CicpProfile, ColorProfile, MatrixCoefficients, TransferCharacteristics,
};

use super::PictureRefusal::{self, Unreadable};
use super::contained::contained;
use super::decoded::Decoded;
use super::raster::{pixels_of, within_limit};

type Named<'a> = ([u8; 4], &'a [u8]);

/// One picture, or a moving one, which has its first frame as a picture beside the others.
pub(super) fn is_avif(file: &[u8]) -> bool {
    matches!(boxes(file).next(), Some((kind, brands)) if kind == *b"ftyp" && {
        let (own, others) = brands.split_at(brands.len().min(4));
        [own].into_iter().chain(others.chunks(4).skip(1)).any(|brand| matches!(brand, b"avif" | b"avis"))
    })
}

pub(super) fn decoded(mut file: Vec<u8>) -> Result<Decoded, PictureRefusal> {
    // The reader takes a moving picture, or one that names another brand first, only as an `avif`.
    file.get_mut(8..12)
        .ok_or(Unreadable)?
        .copy_from_slice(b"avif");
    let AvifData {
        primary_item,
        alpha_item,
        ..
    } = read_avif(&mut file.as_slice()).map_err(|_| Unreadable)?;
    let mut size = measured(&primary_item)?;
    if let Some(opacity) = alpha_item {
        size += measured(&opacity)?;
    }
    drop(primary_item);
    let properties = properties(&file).unwrap_or_default();
    let (profile, turns) = (
        properties.iter().find_map(profile),
        properties.iter().filter_map(turn).collect(),
    );
    let image = contained(size, move || {
        Decoder::from_avif(&file).and_then(Decoder::to_image).ok()
    });
    Ok(Decoded {
        pixels: image.flatten().and_then(pixels).ok_or(Unreadable)?,
        profile,
        turns,
    })
}

/// The pixels of a coded picture by the largest size it names: the decoder makes room by the last
/// it meets.
fn measured(mut units: &[u8]) -> Result<u64, PictureRefusal> {
    const SEQUENCE_HEADER: u8 = 1;
    let mut largest = None;
    while let Some(head) = units.first() {
        if head >> 3 & 15 == SEQUENCE_HEADER {
            let size = AV1Metadata::parse_av1_bitstream(units).map_err(|_| Unreadable)?;
            let pixels = pixels_of(size.max_frame_width.get(), size.max_frame_height.get());
            within_limit(pixels)?;
            largest = largest.max(Some(pixels));
        }
        units = after_unit(*head, units).ok_or(Unreadable)?;
    }
    largest.ok_or(Unreadable)
}

fn after_unit(head: u8, unit: &[u8]) -> Option<&[u8]> {
    let (extended, sized) = (head >> 2 & 1, head >> 1 & 1);
    if sized == 0 {
        return Some(&[]);
    }
    let mut rest = unit.get(1 + usize::from(extended)..)?;
    let mut size = 0;
    for shift in (0..56).step_by(7) {
        let [byte] = take(&mut rest)?;
        size |= usize::from(byte & 127) << shift;
        if byte < 128 {
            break;
        }
    }
    rest.get(size..)
}

fn pixels(image: Image) -> Option<DynamicImage> {
    fn flat<S, const N: usize>(pixels: impl Iterator<Item = [S; N]>) -> Vec<S> {
        pixels.collect::<Vec<_>>().into_flattened()
    }
    macro_rules! picture {
        ($image:ident, $kind:ty, $samples:expr) => {{
            let (pixels, width, height) = $image.into_contiguous_buf();
            let (width, height) = (width.try_into().ok()?, height.try_into().ok()?);
            let samples = flat(pixels.into_iter().map($samples));
            <$kind>::from_raw(width, height, samples).map(DynamicImage::from)
        }};
    }
    match image {
        Image::Rgb8(image) => picture!(image, RgbImage, Into::into),
        Image::Rgba8(image) => picture!(image, RgbaImage, Into::into),
        Image::Gray8(image) => picture!(image, GrayImage, |shade| [shade.value()]),
        Image::Rgb16(image) => picture!(image, ImageBuffer<Rgb<u16>, _>, Into::into),
        Image::Rgba16(image) => picture!(image, ImageBuffer<Rgba<u16>, _>, Into::into),
        Image::Gray16(image) => {
            picture!(image, ImageBuffer<Luma<u16>, _>, |shade| [shade.value()])
        }
    }
}

/// `irot` turns to the left, `imir` says which way it is mirrored.
fn turn((kind, value): &Named) -> Option<Orientation> {
    match (kind, value.first()? & 3) {
        (b"irot", 1) => Some(Orientation::Rotate270),
        (b"irot", 2) => Some(Orientation::Rotate180),
        (b"irot", 3) => Some(Orientation::Rotate90),
        (b"imir", 0) => Some(Orientation::FlipVertical),
        (b"imir", 1) => Some(Orientation::FlipHorizontal),
        _ => None,
    }
}

fn profile((kind, value): &Named) -> Option<ColorProfile> {
    if kind != b"colr" {
        return None;
    }
    match value.split_first_chunk()? {
        (b"prof" | b"rICC", icc) => ColorProfile::new_from_slice(icc).ok(),
        (b"nclx", [_, primaries, ..]) if !matches!(primaries, 1 | 2) => {
            Some(ColorProfile::new_from_cicp(CicpProfile {
                color_primaries: CicpColorPrimaries::try_from(*primaries).ok()?,
                transfer_characteristics: TransferCharacteristics::Srgb,
                matrix_coefficients: MatrixCoefficients::Identity,
                full_range: true,
            }))
        }
        _ => None,
    }
}

/// What the file says of its main picture, in the order in which it is to be done.
fn properties(file: &[u8]) -> Option<Vec<Named<'_>>> {
    let meta = named(file, b"meta")?.get(4..)?;
    let mut main = named(meta, b"pitm")?;
    let [version, ..] = take::<4>(&mut main)?;
    let main = number(&mut main, version > 0)?;
    let all = named(meta, b"iprp")?;
    let values: Vec<Named> = boxes(named(all, b"ipco")?).collect();
    let mut found = Vec::new();
    for (_, mut list) in boxes(all).filter(|(kind, _)| kind == b"ipma") {
        let [version, _, _, flags] = take(&mut list)?;
        for _ in 0..u32::from_be_bytes(take(&mut list)?) {
            let item = number(&mut list, version > 0)?;
            let [count] = take(&mut list)?;
            for _ in 0..count {
                // The first bit says only that a reader must know this property.
                let place = if flags & 1 == 1 {
                    usize::from(u16::from_be_bytes(take(&mut list)?) & 0x7FFF)
                } else {
                    usize::from(take::<1>(&mut list)?[0] & 0x7F)
                };
                let value = place.checked_sub(1).and_then(|place| values.get(place));
                found.extend(value.filter(|_| item == main));
            }
        }
    }
    Some(found)
}

fn number(from: &mut &[u8], long: bool) -> Option<u32> {
    if long {
        take(from).map(u32::from_be_bytes)
    } else {
        take(from).map(u16::from_be_bytes).map(u32::from)
    }
}

fn take<const N: usize>(from: &mut &[u8]) -> Option<[u8; N]> {
    let (taken, rest) = from.split_first_chunk()?;
    *from = rest;
    Some(*taken)
}

fn named<'a>(from: &'a [u8], name: &[u8; 4]) -> Option<&'a [u8]> {
    boxes(from).find_map(|(kind, body)| (kind == *name).then_some(body))
}

/// The boxes one after another, up to the first that is not whole.
fn boxes(mut rest: &[u8]) -> impl Iterator<Item = Named<'_>> {
    from_fn(move || {
        let mut body = rest;
        let size = u32::from_be_bytes(take(&mut body)?);
        let kind = take(&mut body)?;
        let size = match size {
            0 => rest.len(),
            1 => u64::from_be_bytes(take(&mut body)?).try_into().ok()?,
            size => size.try_into().ok()?,
        };
        let next = rest.get(size..)?;
        let head = rest.len() - body.len();
        body = rest.get(head..size)?;
        rest = next;
        Some((kind, body))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> Vec<u8> {
        std::fs::read(format!("tests/fixtures/shop-icons/{name}")).unwrap()
    }

    fn turns(file: &[u8]) -> Vec<Orientation> {
        let properties = properties(file).unwrap_or_default();
        properties.iter().filter_map(turn).collect()
    }

    #[test]
    fn f020_as2_5_only_a_turned_picture_says_that_it_is() {
        assert_eq!(turns(&fixture("plain.avif")), []);
        assert_eq!(turns(&fixture("turned.avif")), [Orientation::Rotate270]);
        let mirrored = turns(&fixture("mirrored.avif"));
        assert_eq!(mirrored, [Orientation::FlipHorizontal]);
    }

    #[test]
    fn f020_sc006_damaged_and_cut_boxes_are_read_as_far_as_they_go() {
        for name in ["turned.avif", "frames.avif", "wide.avif", "wide-cicp.avif"] {
            let whole = fixture(name);
            for at in 0..whole.len() {
                let mut damaged = whole.clone();
                for damage in [0x00, 0x01, 0x7F, 0xFF] {
                    damaged[at] = damage;
                    is_avif(&damaged);
                    turns(&damaged);
                    let _ = measured(&damaged[at..]);
                }
                is_avif(&whole[..at]);
                turns(&whole[..at]);
            }
        }
        assert_eq!(turns(b""), []);
        // A box that says it is larger than any file, and one smaller than its own head.
        for size in [u64::MAX, 1 << 40, 15, 0] {
            let file = [b"\0\0\0\x01meta".as_slice(), &size.to_be_bytes(), &[0; 40]].concat();
            assert_eq!(turns(&file), []);
        }
        assert_eq!(turns(b"\0\0\0\x04meta\0\0\0\0"), []);
    }
}
