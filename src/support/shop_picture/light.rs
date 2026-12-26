//! The light WebP an icon is kept as (020 research R2).

use image::RgbaImage;
use webp::{Encoder, PixelLayout};

use crate::support::pictures::PictureRefusal::{self, Unreadable};
use crate::support::pictures::smaller;

/// The largest place an icon has is 96 points, at three dots a point.
pub(super) const LONGEST_SIDE: u32 = 288;
const MAX_WEBP_BYTES: usize = 100 * 1024;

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
    webp(&smaller(picture, LONGEST_SIDE / 2), false, 60.0)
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
