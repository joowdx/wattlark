//! A picture an owner uploads as the icon of their shop, made into the light one that is kept
//! (020 research R2 to R6).

mod light;
mod svg;
mod svg_limits;

use super::pictures::{Kind, decoded, in_turn};
pub use super::pictures::{MAX_BYTES, PictureRefusal};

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

pub async fn make(file: Vec<u8>) -> Result<ShopPicture, PictureRefusal> {
    in_turn(file, made).await
}

fn made(file: Vec<u8>) -> Result<ShopPicture, PictureRefusal> {
    let kind = Kind::of(&file).ok_or(PictureRefusal::OtherKind)?;
    if let Kind::Svg = kind {
        return Ok(ShopPicture {
            kind: PictureKind::Svg,
            app_picture: Some(svg::drawn(&file)?),
            picture: file,
        });
    }
    Ok(ShopPicture {
        kind: PictureKind::Webp,
        picture: light::encoded(decoded(file, kind)?.light(light::LONGEST_SIDE))?,
        app_picture: None,
    })
}
