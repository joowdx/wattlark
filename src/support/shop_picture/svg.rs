//! A drawing, kept byte for byte once we have drawn it ourselves (020 research R4 to R6).

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

use image::ImageFormat;
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::roxmltree::{Document, Node, ParsingOptions};
use resvg::usvg::{ImageHrefResolver, ImageKind, Options, Tree};

use super::PictureRefusal::{self, HeavySvg, SvgSize, SvgText, Unreadable};
use super::{Kind, raster, svg_limits};

const MAX_BYTES: usize = 200 * 1024;
/// A drawing in a drawing in a drawing.
const MAX_DEPTH: usize = 3;
const NAMESPACE: &str = "http://www.w3.org/2000/svg";
const BYTE_ORDER_MARK: &[u8] = b"\xEF\xBB\xBF";

/// XML whose root is `svg`, also when the rest of it is broken.
pub(super) fn is_svg(file: &[u8]) -> bool {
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

/// The WebP the attendant app shows of a drawing.
pub(super) fn drawn(file: &[u8]) -> Result<Vec<u8>, PictureRefusal> {
    if file.len() > MAX_BYTES {
        return Err(HeavySvg);
    }
    let tree = Inside::default().read(file, 1)?;
    let size = tree.size();
    let scale = raster::LONGEST_SIDE as f32 / size.width().max(size.height());
    let side = |length: f32| ((length * scale).round() as u32).max(1);
    let (width, height) = (side(size.width()), side(size.height()));
    let transform = Transform::from_scale(scale, scale);
    svg_limits::check_work(&tree, transform, width, height)?;
    let mut canvas = Pixmap::new(width, height).ok_or(Unreadable)?;
    resvg::render(&tree, transform, &mut canvas.as_mut());
    let picture = image::RgbaImage::from_raw(width, height, canvas.take_demultiplied());
    raster::encoded(picture.ok_or(Unreadable)?)
}

/// By a box to draw in, or else by both sides. Without them a browser draws at a size of its own and
/// cuts what does not fit, and `usvg` measures the drawing instead.
fn says_its_size(root: Node) -> bool {
    let has_box = root.attribute("viewBox").is_some_and(|sides| {
        let sides = sides.split([' ', ',', '\t', '\r', '\n']);
        let sides: Result<Vec<f32>, _> = sides
            .filter(|side| !side.is_empty())
            .map(str::parse)
            .collect();
        matches!(sides.as_deref(), Ok([_, _, width, height]) if *width > 0.0 && *height > 0.0)
    });
    let is_length = |side| {
        root.attribute(side).is_some_and(|length| {
            let length = length.trim();
            length.starts_with(|first: char| first.is_ascii_digit() || matches!(first, '.' | '+'))
                && !length.ends_with('%')
        })
    };
    has_box || (is_length("width") && is_length("height"))
}

/// What was met so far of the pictures inside a drawing, which the reader asks for one by one.
#[derive(Default)]
struct Inside {
    pixels: AtomicU64,
    refusal: OnceLock<PictureRefusal>,
}

impl Inside {
    fn read(&self, file: &[u8], depth: usize) -> Result<Tree, PictureRefusal> {
        let text = std::str::from_utf8(file).map_err(|_| Unreadable)?;
        svg_limits::check_entities(text)?;
        let options = ParsingOptions {
            allow_dtd: true,
            ..ParsingOptions::default()
        };
        let document = Document::parse_with_options(text, options).map_err(|_| Unreadable)?;
        // Without the namespace no browser takes it for a drawing.
        if !document.root_element().has_tag_name((NAMESPACE, "svg")) {
            return Err(Unreadable);
        }
        let words = |name| (NAMESPACE, name);
        if document.descendants().any(|element| {
            element.has_tag_name(words("text")) || element.has_tag_name(words("foreignObject"))
        }) {
            return Err(SvgText);
        }
        if !says_its_size(document.root_element()) {
            return Err(SvgSize);
        }
        svg_limits::check_copies(&document)?;
        let options = Options {
            image_href_resolver: ImageHrefResolver {
                resolve_data: Box::new(|_, data, _| {
                    let picture = self.picture(data, depth);
                    picture
                        .map_err(|refusal| self.refusal.get_or_init(|| refusal))
                        .ok()
                }),
                // No picture from outside: not from an address, not from a file.
                resolve_string: Box::new(|_, _| None),
            },
            ..Options::default()
        };
        let tree = Tree::from_xmltree(&document, &options);
        match self.refusal.get() {
            Some(refusal) => Err(*refusal),
            None => tree.map_err(|_| Unreadable),
        }
    }

    /// A picture inside, by what it is and not by what it is called, measured and not yet unpacked.
    fn picture(&self, data: Arc<Vec<u8>>, depth: usize) -> Result<ImageKind, PictureRefusal> {
        let format = match Kind::of(&data).ok_or(Unreadable)? {
            Kind::Raster(format) => format,
            Kind::Svg if depth < MAX_DEPTH => {
                return self.read(&data, depth + 1).map(ImageKind::SVG);
            }
            Kind::Svg | Kind::Avif => return Err(Unreadable),
        };
        let kind = match format {
            ImageFormat::Png => ImageKind::PNG,
            ImageFormat::Jpeg => ImageKind::JPEG,
            ImageFormat::WebP => ImageKind::WEBP,
            _ => return Err(Unreadable),
        };
        let pixels = raster::pixels_in(&data, format)?;
        // Together, for each is unpacked again wherever it is shown.
        let before = self.pixels.fetch_add(pixels, Ordering::Relaxed);
        raster::within_limit(before + pixels)?;
        Ok(kind(data))
    }
}
