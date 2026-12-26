//! What a file holds, whatever it is called.

use image::ImageFormat;

const BYTE_ORDER_MARK: &[u8] = b"\xEF\xBB\xBF";

/// What a file holds, by its first bytes and never by its name.
pub(in crate::support) enum Kind {
    Svg,
    Avif,
    Raster(ImageFormat),
}

impl Kind {
    pub fn of(file: &[u8]) -> Option<Self> {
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
            _ if super::avif::is_avif(file) => Some(Self::Avif),
            _ if is_svg(file) => Some(Self::Svg),
            _ => None,
        }
    }
}

/// XML whose root is `svg`, also when the rest of it is broken.
fn is_svg(file: &[u8]) -> bool {
    let mut rest = file.strip_prefix(BYTE_ORDER_MARK).unwrap_or(file);
    loop {
        rest = rest.trim_ascii_start();
        let end: &[u8] = match rest {
            [b'<', b'?', ..] => b"?>",
            [b'<', b'!', b'-', b'-', ..] => b"-->",
            _ => break,
        };
        let Some(at) = rest.windows(end.len()).position(|part| part == end) else {
            return false;
        };
        rest = &rest[at + end.len()..];
    }
    // XML has it that a document type is called what the root is called.
    let root = match rest.strip_prefix(b"<!DOCTYPE") {
        Some(name) => name.trim_ascii_start(),
        None => rest.strip_prefix(b"<").unwrap_or_default(),
    };
    let ends = |byte: &u8| byte.is_ascii_whitespace() || matches!(byte, b'>' | b'/' | b'[');
    let name = root.split(ends).next().unwrap_or_default();
    name == b"svg" || name.ends_with(b":svg")
}
