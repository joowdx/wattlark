//! What every picture goes through on its way to the light one that is kept: made small, in sRGB,
//! upright (020 research R2 and R3).

use image::metadata::Orientation;
use image::{DynamicImage, GenericImageView, Rgba, Rgba32FImage, RgbaImage, imageops::FilterType};
use moxcms::{ColorProfile, DataColorSpace, Layout, TransformOptions};

/// A picture as its file holds it, with what is still to be done to it.
pub(in crate::support) struct Decoded {
    pub pixels: DynamicImage,
    pub profile: Option<ColorProfile>,
    /// Done one after another.
    pub turns: Vec<Orientation>,
}

impl Decoded {
    /// The pixels alone, upright and with no side over `longest`.
    pub fn light(self, longest: u32) -> RgbaImage {
        let grey = !self.pixels.color().has_color();
        let mut pixels = fitted(self.pixels, longest);
        if let Some(profile) = self.profile {
            to_srgb(&mut pixels, &profile, grey);
        }
        let mut upright = DynamicImage::ImageRgba32F(pixels);
        for turn in self.turns {
            upright.apply_orientation(turn);
        }
        upright.into_rgba8()
    }
}

/// The same picture with no side over `longest`.
pub(in crate::support) fn smaller(picture: RgbaImage, longest: u32) -> RgbaImage {
    DynamicImage::ImageRgba32F(fitted(DynamicImage::ImageRgba8(picture), longest)).into_rgba8()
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
