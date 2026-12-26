//! Pictures people give us: which files are taken, and how they are unpacked, one at a time (020
//! research R2 to R9). It knows no shop, no request and no clock, and opens no file or connection.

mod avif;
mod contained;
mod decoded;
mod kind;
pub mod photo;
mod raster;

use serde::Serialize;
use tokio::sync::Semaphore;
use tokio::task::spawn_blocking;

pub(super) use decoded::{Decoded, smaller};
pub(super) use kind::Kind;
pub(super) use raster::{dimensions, pixels_of, within_limit};

/// The largest file taken, whatever its kind.
pub const MAX_BYTES: usize = 10 * 1024 * 1024;

/// The largest file, and the words for a larger one: for a page that says so before it is sent.
#[derive(Serialize)]
pub struct Limit {
    bytes: usize,
    message: String,
}

impl Default for Limit {
    fn default() -> Self {
        Self {
            bytes: MAX_BYTES,
            message: PictureRefusal::TooHeavy.to_string(),
        }
    }
}

/// Why a file is not taken, in the words that stand beside the field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PictureRefusal {
    #[error("This picture is over 10 MB. Export a smaller one.")]
    TooHeavy,
    #[error("This kind of file cannot be used. Choose an SVG, PNG, JPEG, WebP or AVIF.")]
    OtherKind,
    #[error("This picture cannot be read. Try another file.")]
    Unreadable,
    #[error("This picture is over 50 megapixels. Export a smaller one.")]
    TooManyPixels,
    #[error(
        "This SVG is too heavy, usually because it has a photo in it. Export it as PNG instead."
    )]
    HeavySvg,
    #[error(
        "This SVG has text that is not turned into shapes, so each device would show it in another font. Turn it into shapes, or export it as PNG."
    )]
    SvgText,
    #[error(
        "This SVG does not say how large it is, so a browser would cut it. Export it with a width and a height, or export it as PNG."
    )]
    SvgSize,
    #[error("Choose a photo. An SVG is a drawing.")]
    Drawing,
    #[error("This kind of file cannot be used. Choose a JPEG, PNG, WebP or AVIF.")]
    NoPhoto,
}

static TURN: Semaphore = Semaphore::const_new(1);

/// One picture at a time for the whole server, off the path of sales and readings (research R9).
pub(super) async fn in_turn<T: Send + 'static>(
    file: Vec<u8>,
    make: impl FnOnce(Vec<u8>) -> Result<T, PictureRefusal> + Send + 'static,
) -> Result<T, PictureRefusal> {
    if file.len() > MAX_BYTES {
        return Err(PictureRefusal::TooHeavy);
    }
    let turn = TURN.acquire().await;
    // The turn goes along, so it lasts as long as the work, also when nobody waits for it any more.
    let work = spawn_blocking(move || {
        let _turn = turn;
        make(file)
    });
    // A decoder that panics on a damaged file has not read it.
    work.await.unwrap_or(Err(PictureRefusal::Unreadable))
}

pub(super) fn decoded(file: Vec<u8>, kind: Kind) -> Result<Decoded, PictureRefusal> {
    match kind {
        Kind::Svg => Err(PictureRefusal::Drawing),
        Kind::Avif => avif::decoded(file),
        Kind::Raster(format) => raster::decoded(&file, format),
    }
}
