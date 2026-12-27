//! The files that are not taken as the icon of a shop, each with one clear sentence (spec 020,
//! US2, SC-006), on the module alone.

use std::io::Cursor;
use std::process::Command;
use std::time::{Duration, Instant};

use app::support::shop_picture::PictureRefusal::{
    self, HeavySvg, OtherKind, SvgSize, SvgText, TooHeavy, TooManyPixels, Unreadable,
};
use app::support::shop_picture::{MAX_BYTES, PictureKind, make};
use app::support::tplink::crypto::base64_encode;
use image::{DynamicImage, GrayImage, ImageFormat, RgbImage};

const NS: &str = r#"xmlns="http://www.w3.org/2000/svg" xmlns:x="http://www.w3.org/1999/xlink""#;
const SQUARE: &str = r#"<rect width="9" height="9"/>"#;

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(format!("tests/fixtures/shop-icons/{name}")).unwrap()
}

fn file(picture: impl Into<DynamicImage>, format: ImageFormat) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    picture.into().write_to(&mut out, format).unwrap();
    out.into_inner()
}

fn colours(x: u32, y: u32) -> image::Rgb<u8> {
    image::Rgb([x as u8, y as u8, (x * y) as u8])
}

fn photo(format: ImageFormat) -> Vec<u8> {
    file(RgbImage::from_fn(300, 200, colours), format)
}

fn svg(inside: &str) -> Vec<u8> {
    format!(r#"<svg {NS} viewBox="0 0 9 9">{inside}</svg>"#).into_bytes()
}

/// A PNG that says how large it is and then holds one pixel.
fn png_of(width: u32, height: u32) -> Vec<u8> {
    let mut png = file(RgbImage::new(1, 1), ImageFormat::Png);
    png[16..20].copy_from_slice(&width.to_be_bytes());
    png[20..24].copy_from_slice(&height.to_be_bytes());
    let check = crc(&png[12..29]).to_be_bytes();
    png[29..33].copy_from_slice(&check);
    png
}

/// A WebP that says 300 by 200, and whose frame says 16,383 by 16,383.
fn large_frame() -> Vec<u8> {
    let lossy = webp::Encoder::from_rgb(&[90; 300 * 200 * 3], 300, 200).encode(80.0);
    let mut chunks = b"WEBPVP8X\x0a\0\0\0\0\0\0\0\x2b\x01\0\xc7\0\0".to_vec();
    chunks.extend(&lossy[12..]);
    chunks[36..40].copy_from_slice(&[0xFF, 0x3F, 0xFF, 0x3F]);
    let size = u32::try_from(chunks.len()).unwrap().to_le_bytes();
    [b"RIFF".as_slice(), &size, &chunks].concat()
}

fn crc(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(u32::MAX, |sum, byte| {
        (0..8).fold(sum ^ u32::from(*byte), |sum, _| {
            sum >> 1 ^ if sum & 1 == 1 { 0xEDB8_8320 } else { 0 }
        })
    })
}

async fn assert_refused(name: &str, file: Vec<u8>, expected: PictureRefusal) {
    let start = Instant::now();
    let made = make(file).await.map(|made| made.kind);
    assert_eq!(made, Err(expected), "{name}");
    assert!(
        start.elapsed() < Duration::from_secs(3),
        "{name}: {:?}",
        start.elapsed()
    );
}

async fn assert_taken(name: &str, file: Vec<u8>, kind: PictureKind) {
    let made = make(file).await;
    assert_eq!(made.map(|made| made.kind), Ok(kind), "{name}");
}

#[tokio::test]
async fn f020_sc006_another_kind_of_file_is_refused_whatever_its_name_says() {
    for (name, file) in [
        (
            "HEIC",
            b"\0\0\0\x18ftypheic\0\0\0\0mif1heic\0\0\0\x08mdat".to_vec(),
        ),
        (
            "GIF",
            b"GIF89a\x01\0\x01\0\0\0\0,\0\0\0\0\x01\0\x01\0\0\x02\x01\0\0;".to_vec(),
        ),
        (
            "a PDF, an Illustrator file or a PDF named .png",
            b"%PDF-1.6\n%<svg>\n".to_vec(),
        ),
        (
            "an old Illustrator file",
            b"%!PS-Adobe-3.0 EPSF-3.0\n".to_vec(),
        ),
        ("a zipped SVG", b"\x1f\x8b\x08\0\0\0\0\0\0\x03<svg".to_vec()),
        (
            "a web page",
            b"<!DOCTYPE html><html><svg></svg></html>".to_vec(),
        ),
        (
            "other XML",
            b"<?xml version=\"1.0\"?><plist><svg/></plist>".to_vec(),
        ),
        ("a name that starts alike", b"<svgs/>".to_vec()),
        (
            "words",
            b"<svg is what I would like".iter().rev().copied().collect(),
        ),
        ("nothing", Vec::new()),
    ] {
        assert_refused(name, file, OtherKind).await;
    }
    // Nobody tells the module a name: a JPEG called .png is a JPEG.
    assert_taken("JPEG", photo(ImageFormat::Jpeg), PictureKind::Webp).await;
}

#[tokio::test]
async fn f020_sc006_a_file_cut_short_is_refused_and_the_next_one_is_taken() {
    for (name, whole) in [
        ("png", photo(ImageFormat::Png)),
        ("jpeg", photo(ImageFormat::Jpeg)),
        ("webp", photo(ImageFormat::WebP)),
        ("avif", fixture("seethrough.avif")),
        ("moving avif", fixture("frames.avif")),
        ("svg", svg(SQUARE)),
    ] {
        for part in [3, 5, 9] {
            let cut = whole[..whole.len() * part / 10].to_vec();
            assert_refused(name, cut, Unreadable).await;
        }
        let mut cut = whole.clone();
        cut.truncate(whole.len() - 40);
        assert_refused(name, cut, Unreadable).await;
        let kept = make(whole).await;
        assert!(kept.is_ok(), "{name} whole, after a refusal");
    }
}

#[tokio::test]
async fn f020_sc006_damage_anywhere_never_stops_the_server() {
    for format in [ImageFormat::Png, ImageFormat::Jpeg, ImageFormat::WebP] {
        let whole = file(RgbImage::from_fn(40, 30, colours), format);
        for at in 0..whole.len().min(400) {
            let mut damaged = whole.clone();
            damaged[at] ^= 1 << (at % 8);
            let _ = make(damaged).await;
        }
        assert_taken("a whole one after all that", whole, PictureKind::Webp).await;
    }
}

/// In a process of its own: a panic of this decoder is held where it happens, inside the panic hook
/// (`contained.rs`), and the test harness would wait for that hook at its end.
#[test]
fn f020_sc006_a_damaged_avif_is_refused_and_the_next_one_is_taken() {
    const ALONE: &str = "F020_DAMAGED_AVIF";
    if std::env::var_os(ALONE).is_some() {
        let ended = std::thread::spawn(damaged_avif).join();
        std::process::exit(i32::from(ended.is_err()));
    }
    let name = concat!(
        "f020_shop_picture_refusals::",
        "f020_sc006_a_damaged_avif_is_refused_and_the_next_one_is_taken"
    );
    let alone = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env(ALONE, "1")
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&alone.stderr);
    assert!(alone.status.success(), "{}: {said}", alone.status);
    assert!(said.contains("rav1d"), "the decoder did not panic: {said}");
}

#[tokio::main]
async fn damaged_avif() {
    let whole = fixture("seethrough.avif");
    for from_the_end in [900, 1_500, 2_500] {
        let mut damaged = whole.clone();
        let at = whole.len() - from_the_end;
        for byte in &mut damaged[at..at + 400] {
            *byte ^= 0x5A;
        }
        assert_refused("damaged", damaged, Unreadable).await;
        assert_taken("whole", whole.clone(), PictureKind::Webp).await;
    }
}

#[tokio::test]
async fn f020_sc006_over_10_mb_is_refused_and_exactly_10_mb_is_not() {
    let mut padded = photo(ImageFormat::Png);
    padded.resize(MAX_BYTES, 0);
    assert_taken("10 MB", padded.clone(), PictureKind::Webp).await;
    padded.push(0);
    assert_refused("one byte more", padded, TooHeavy).await;
}

#[tokio::test]
async fn f020_sc006_over_50_megapixels_is_refused_before_it_is_unpacked() {
    for (width, height) in [
        (8_500, 6_000),
        (3, 16_666_667),
        (2_000_000_000, 2_000_000_000),
    ] {
        assert_refused("png", png_of(width, height), TooManyPixels).await;
    }
    let mut webp = photo(ImageFormat::WebP);
    // Without loss: 14 bits of width less one, 14 of height less one, after the signature.
    webp[21..25].copy_from_slice(&(8_499_u32 | 5_999 << 14).to_le_bytes());
    assert_refused("webp", webp, TooManyPixels).await;
    let mut jpeg = photo(ImageFormat::Jpeg);
    let frame = jpeg
        .windows(2)
        .position(|marker| marker == [0xFF, 0xC0])
        .unwrap();
    jpeg[frame + 5..frame + 9].copy_from_slice(&[0x17, 0x70, 0x21, 0x34]);
    assert_refused("jpeg", jpeg, TooManyPixels).await;
    assert_refused(
        "a large frame in a small webp",
        large_frame(),
        TooManyPixels,
    )
    .await;

    let exact = file(GrayImage::new(10_000, 5_000), ImageFormat::Png);
    assert_taken("exactly 50 megapixels", exact, PictureKind::Webp).await;
}

#[tokio::test]
async fn f020_sc006_an_svg_over_200_kb_is_refused_and_exactly_200_kb_is_not() {
    let mut padded = svg(SQUARE);
    padded.resize(200 * 1024, b' ');
    assert_taken("200 KB", padded.clone(), PictureKind::Svg).await;
    padded.push(b' ');
    assert_refused("one byte more", padded, HeavySvg).await;
    let mut broken = b"<svg><text>".to_vec();
    broken.resize(300 * 1024, b'<');
    assert_refused("heavy before all else", broken, HeavySvg).await;
}

/// A browser draws it at its own size and cuts it, where the app would show it whole (FR-017).
#[tokio::test]
async fn f020_sc006_an_svg_that_does_not_say_its_size_is_refused() {
    let sized = |size: &str| format!("<svg {NS} {size}>{SQUARE}</svg>").into_bytes();
    for size in [
        "",
        r#"width="9""#,
        r#"width="100%" height="100%""#,
        r#"width="auto" height="auto""#,
        r#"viewBox="0 0 0 9""#,
        r#"viewBox="0 0 9""#,
    ] {
        assert_refused(size, sized(size), SvgSize).await;
    }
    let inner = percent(&sized(""));
    let inside = format!(r#"<image width="9" height="9" href="data:image/svg+xml,{inner}"/>"#);
    assert_refused("in a drawing inside", svg(&inside), SvgSize).await;
    for size in [
        r#"width="9" height=" 9px""#,
        r#"viewBox="0,0,9,9" width="100%""#,
        r#"viewBox="0 0 0 9" width="9" height=".9cm""#,
    ] {
        assert_taken(size, sized(size), PictureKind::Svg).await;
    }
}

#[tokio::test]
async fn f020_sc006_an_svg_with_text_is_refused() {
    for (name, inside) in [
        ("text", "<text>Suds</text>"),
        ("deep inside", "<defs><g><text x=\"1\"/></g></defs>"),
        (
            "a web page inside",
            "<foreignObject><p>Suds</p></foreignObject>",
        ),
        (
            "prefixed",
            "<s:text xmlns:s=\"http://www.w3.org/2000/svg\">Suds</s:text>",
        ),
    ] {
        assert_refused(name, svg(&format!("{SQUARE}{inside}")), SvgText).await;
    }
    let inner = percent(&svg("<text>Suds</text>"));
    let inside = format!(r#"<image width="9" height="9" href="data:image/svg+xml,{inner}"/>"#);
    assert_refused("in a drawing inside", svg(&inside), SvgText).await;
    // A title is not drawn, and neither is an element of another program that is called the same.
    let named = "<title>Suds</title><my:text xmlns:my=\"urn:my\">Suds</my:text>";
    assert_taken(
        "a title",
        svg(&format!("{named}{SQUARE}")),
        PictureKind::Svg,
    )
    .await;
}

#[tokio::test]
async fn f020_sc006_an_svg_that_cannot_be_drawn_is_refused() {
    let doctype = |entities: &str, inside: &str| {
        let svg = String::from_utf8(svg(&format!("<desc>{inside}</desc>{SQUARE}"))).unwrap();
        format!("<!DOCTYPE svg [{entities}]>{svg}").into_bytes()
    };
    let nested: String = (1..10)
        .map(|at| {
            format!(
                "<!ENTITY e{at} \"{}\">",
                format!("&e{};", at - 1).repeat(10)
            )
        })
        .collect();
    let long = format!("<!ENTITY e \"{}\">", "a".repeat(100_000));
    for (name, file) in [
        ("broken XML", svg("<g>")),
        (
            "no size at all",
            format!("<svg {NS} width=\"0\" height=\"0\">{SQUARE}</svg>").into_bytes(),
        ),
        ("not of this alphabet", [svg(SQUARE), vec![0xFF]].concat()),
        (
            "no namespace",
            b"<svg viewBox=\"0 0 9 9\"><path d=\"M0 0H9V9z\"/></svg>".to_vec(),
        ),
        (
            "entities that multiply",
            doctype(&format!("<!ENTITY e0 \"ha\">{nested}"), "&e9;"),
        ),
        (
            "one long entity many times",
            doctype(&long, &"&e;".repeat(20_000)),
        ),
        (
            "a hidden entity",
            doctype(&format!("<!-- \" -->{long}<!-- -->"), &"&e;".repeat(20_000)),
        ),
        (
            "a GIF inside",
            svg(
                r#"<image width="9" height="9" href="data:image/gif;base64,R0lGODlhAQABAAAAACw="/>"#,
            ),
        ),
    ] {
        assert_refused(name, file, Unreadable).await;
    }
}

#[tokio::test]
async fn f020_sc006_an_svg_made_to_keep_the_server_busy_is_refused() {
    let copies = |levels: u32| {
        let mut inside = format!("<g id=\"c0\">{SQUARE}</g>");
        for level in 1..=levels {
            let copy = format!("<use x:href=\"#c{}\"/>", level - 1);
            inside += &format!("<g id=\"c{level}\">{}</g>", copy.repeat(10));
        }
        svg(&inside)
    };
    let filter = |with: &str, times: usize| {
        let square = r#"<rect width="9" height="9" filter="url(#f)"/>"#.repeat(times);
        svg(&format!("<filter id=\"f\">{with}</filter>{square}"))
    };
    let pattern = r##"<pattern id="p" width="3000" height="3000" patternUnits="userSpaceOnUse">
        <rect width="3000" height="3000"/></pattern><rect width="9" height="9" fill="url(#p)"/>"##;
    let marker = format!(
        "<marker id=\"m\">{}</marker><path marker-mid=\"url(#m)\" d=\"M0 0{}\"/>",
        SQUARE.repeat(2_000),
        "h1".repeat(50_000)
    );
    let styled = format!(
        "<style>rect{{mask:url(#m)}}</style><mask id=\"m\">{}</mask>{}",
        "<path d=\"M0 0H9V9z\"/>".repeat(3_000),
        SQUARE.repeat(4_000)
    );
    let layers = |depth: usize| {
        let inside = "<rect width=\"900\" height=\"900\"/>";
        svg(&format!(
            "{}{inside}{}",
            "<g opacity=\".9\">".repeat(depth),
            "</g>".repeat(depth)
        ))
    };
    let deep = svg(&format!(
        "{}{}",
        "<g>".repeat(25_000),
        "</g>".repeat(25_000)
    ));
    let dashes = r#"<path d="M0 0H9V9H0z" fill="none" stroke="red" stroke-dasharray=".0001"/>"#;
    for (name, file) in [
        ("a million copies", copies(6)),
        ("a thousand million copies", copies(9)),
        ("a huge pattern", svg(pattern)),
        (
            "endless clouds",
            filter(
                "<feTurbulence baseFrequency=\".1\" numOctaves=\"9999\"/>",
                1,
            ),
        ),
        (
            "a wide brush",
            filter("<feMorphology operator=\"dilate\" radius=\"5\"/>", 1),
        ),
        (
            "very many blurs",
            filter("<feGaussianBlur stdDeviation=\"1\"/>", 3_000),
        ),
        ("markers", svg(&marker)),
        ("a mask by a style", svg(&styled)),
        ("a pile of layers", layers(900)),
        ("a deep nest", deep),
        ("dust", svg(&dashes.repeat(1_000))),
    ] {
        assert_refused(name, file, Unreadable).await;
    }
    assert_taken("a hundred copies", copies(2), PictureKind::Svg).await;
    assert_taken("a few layers", layers(20), PictureKind::Svg).await;
    let shadow = "<feGaussianBlur stdDeviation=\".3\"/><feOffset dx=\".2\"/>\
                  <feMerge><feMergeNode/><feMergeNode in=\"SourceGraphic\"/></feMerge>";
    assert_taken("shadows", filter(shadow, 10), PictureKind::Svg).await;
}

#[tokio::test]
async fn f020_sc006_a_picture_inside_an_svg_is_measured_before_it_is_unpacked() {
    let bomb = png_of(60_000, 60_000);
    let mut lines = base64_encode(&bomb);
    for at in (76..lines.len()).step_by(77) {
        lines.insert(at, '\n');
    }
    let image = |address: &str| {
        svg(&format!(
            r#"<image width="9" height="9" x:href="{address}"/>"#
        ))
    };
    let base64 = format!("data:image/png;base64,{lines}");
    let nested = percent(&image(&base64));
    for (name, file) in [
        ("base64 in lines", image(&base64)),
        (
            "percent signs",
            image(&format!("data:image/png,{}", percent(&bomb))),
        ),
        (
            "called a JPEG",
            image(&format!("data:image/jpeg,{}", percent(&bomb))),
        ),
        (
            "called nothing",
            image(&format!("data:,{}", percent(&bomb))),
        ),
        (
            "in a drawing inside",
            image(&format!("data:image/svg+xml,{nested}")),
        ),
        (
            "of a filter",
            svg(&format!(
                r#"<filter id="f"><feImage x:href="{base64}"/></filter><rect width="9" height="9" filter="url(#f)"/>"#
            )),
        ),
    ] {
        assert_refused(name, file, TooManyPixels).await;
    }
}

fn percent(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("%{byte:02X}")).collect()
}
