//! A picture an owner uploads as the icon of their shop, made into the light one that is kept
//! (020 research R2 to R6). It knows no shop, no request and no clock, and opens no file or connection.

mod avif;
mod contained;
mod raster;
mod svg;
mod svg_limits;

use image::ImageFormat;
use tokio::sync::Semaphore;
use tokio::task::spawn_blocking;

/// The largest file taken, whatever its kind.
pub const MAX_BYTES: usize = 10 * 1024 * 1024;

/// What the site shows, and for an SVG also the WebP the attendant app shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShopPicture {
    pub kind: PictureKind,
    pub picture: Vec<u8>,
    pub app_picture: Option<Vec<u8>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PictureKind {
    Svg,
    Webp,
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
}

static TURN: Semaphore = Semaphore::const_new(1);

/// One picture at a time for the whole server, off the path of sales and readings (research R9).
pub async fn make(file: Vec<u8>) -> Result<ShopPicture, PictureRefusal> {
    if file.len() > MAX_BYTES {
        return Err(PictureRefusal::TooHeavy);
    }
    let turn = TURN.acquire().await;
    // The turn goes along, so it lasts as long as the work, also when nobody waits for it any more.
    let work = spawn_blocking(move || {
        let _turn = turn;
        made(file)
    });
    // A decoder that panics on a damaged file has not read it.
    work.await.unwrap_or(Err(PictureRefusal::Unreadable))
}

fn made(file: Vec<u8>) -> Result<ShopPicture, PictureRefusal> {
    let decoded = match Kind::of(&file).ok_or(PictureRefusal::OtherKind)? {
        Kind::Svg => {
            return Ok(ShopPicture {
                kind: PictureKind::Svg,
                app_picture: Some(svg::drawn(&file)?),
                picture: file,
            });
        }
        Kind::Avif => avif::decoded(file)?,
        Kind::Raster(format) => raster::decoded(&file, format)?,
    };
    Ok(ShopPicture {
        kind: PictureKind::Webp,
        picture: raster::light(decoded)?,
        app_picture: None,
    })
}

/// What a file holds, by its first bytes and never by its name.
enum Kind {
    Svg,
    Avif,
    Raster(ImageFormat),
}

impl Kind {
    fn of(file: &[u8]) -> Option<Self> {
        match file {
            [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1A, b'\n', ..] => {
                Some(Self::Raster(ImageFormat::Png))
            }
            [0xFF, 0xD8, 0xFF, ..] => Some(Self::Raster(ImageFormat::Jpeg)),
            [
                b'R',
                b'I',
                b'F',
                b'F',
                _,
                _,
                _,
                _,
                b'W',
                b'E',
                b'B',
                b'P',
                ..,
            ] => Some(Self::Raster(ImageFormat::WebP)),
            _ if avif::is_avif(file) => Some(Self::Avif),
            _ if svg::is_svg(file) => Some(Self::Svg),
            _ => None,
        }
    }
}
