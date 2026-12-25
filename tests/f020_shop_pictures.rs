//! What becomes of a picture an owner uploads as the icon of their shop (spec 020, US2), on the
//! module alone. Files our libraries cannot write are in `tests/fixtures/shop-icons`.

use std::io::Cursor;

use app::support::shop_picture::{PictureKind, ShopPicture, make};
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use image::codecs::webp::WebPEncoder;
use image::{DynamicImage, ImageEncoder, ImageFormat, Rgb, RgbImage, Rgba, RgbaImage};

const RED: [u8; 3] = [220, 20, 20];
const GREEN: [u8; 3] = [20, 180, 20];
const BLUE: [u8; 3] = [20, 20, 220];
const YELLOW: [u8; 3] = [230, 220, 20];

/// Red, green / blue, yellow: whichever way it is turned, the corners tell.
fn corners(width: u32, height: u32) -> RgbImage {
    RgbImage::from_fn(width, height, |x, y| {
        let rows = [[RED, GREEN], [BLUE, YELLOW]];
        Rgb(rows[(2 * y / height) as usize][(2 * x / width) as usize])
    })
}

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(format!("tests/fixtures/shop-icons/{name}")).unwrap()
}

fn file(picture: impl Into<DynamicImage>, format: ImageFormat) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    picture.into().write_to(&mut out, format).unwrap();
    out.into_inner()
}

/// What a camera writes beside the picture: who took it, with what, where, and how it was held.
fn camera_notes(orientation: u8) -> Vec<u8> {
    let mut notes = b"II*\0\x08\0\0\0\x04\0".to_vec();
    notes.extend(b"\x0f\x01\x02\0\x08\0\0\0\x3e\0\0\0"); // make
    notes.extend([0x12, 0x01, 3, 0, 1, 0, 0, 0, orientation, 0, 0, 0]);
    notes.extend(b"\x3b\x01\x02\0\x0b\0\0\0\x46\0\0\0"); // artist
    notes.extend(b"\x98\x82\x02\0\x0d\0\0\0\x51\0\0\0"); // copyright, here the place
    notes.extend(b"\0\0\0\0WashCam\0Mia Santos\x0014.60,120.98\0");
    notes
}

/// `picture` in each kind our libraries can write, held as `orientation` says.
fn from_a_camera(picture: &RgbImage, orientation: u8) -> [(&'static str, Vec<u8>); 3] {
    fn written(mut to: impl ImageEncoder, picture: &RgbImage, orientation: u8) {
        to.set_exif_metadata(camera_notes(orientation)).unwrap();
        let (width, height) = picture.dimensions();
        to.write_image(picture, width, height, image::ExtendedColorType::Rgb8)
            .unwrap();
    }
    let (mut jpeg, mut png, mut webp) = (Vec::new(), Vec::new(), Vec::new());
    written(
        JpegEncoder::new_with_quality(&mut jpeg, 95),
        picture,
        orientation,
    );
    written(PngEncoder::new(&mut png), picture, orientation);
    written(WebPEncoder::new_lossless(&mut webp), picture, orientation);
    [("jpeg", jpeg), ("png", png), ("webp", webp)]
}

async fn made(name: &str, file: Vec<u8>) -> ShopPicture {
    make(file)
        .await
        .unwrap_or_else(|refusal| panic!("{name}: {refusal}"))
}

fn seen(webp: &[u8]) -> RgbaImage {
    assert!(webp.len() <= 100 * 1024, "{} bytes", webp.len());
    image::load_from_memory_with_format(webp, ImageFormat::WebP)
        .unwrap()
        .into_rgba8()
}

/// The WebP that is kept of a file that is not an SVG.
async fn kept(name: &str, file: Vec<u8>) -> RgbaImage {
    let made = made(name, file).await;
    assert_eq!(made.kind, PictureKind::Webp, "{name}");
    assert_eq!(made.app_picture, None, "{name}: one picture for all");
    seen(&made.picture)
}

/// The WebP the tablet gets of an SVG.
async fn drawn(name: &str, svg: &str) -> RgbaImage {
    let made = made(name, svg.as_bytes().to_vec()).await;
    assert_eq!(made.kind, PictureKind::Svg, "{name}");
    assert_eq!(made.picture, svg.as_bytes(), "{name}: byte for byte");
    seen(&made.app_picture.expect(name))
}

#[track_caller]
fn assert_near(name: &str, seen: Rgba<u8>, expected: [u8; 3], within: f32) {
    for (seen, expected) in seen.0.into_iter().zip(expected) {
        let apart = (f32::from(seen) - f32::from(expected)).abs();
        assert!(apart <= within, "{name}: {seen} is not {expected}");
    }
    assert_eq!(seen.0[3], 255, "{name}: opaque");
}

#[track_caller]
fn assert_corners(name: &str, picture: &RgbaImage) {
    let (width, height) = picture.dimensions();
    for (x, y, colour) in [(1, 1, RED), (3, 1, GREEN), (1, 3, BLUE), (3, 3, YELLOW)] {
        assert_near(
            name,
            *picture.get_pixel(width * x / 4, height * y / 4),
            colour,
            6.0,
        );
    }
}

#[tokio::test]
async fn f020_as2_1_a_large_picture_of_each_kind_becomes_a_whole_light_webp() {
    let large = corners(640, 320);
    for (name, file) in [
        ("png", file(large.clone(), ImageFormat::Png)),
        ("jpeg", file(large.clone(), ImageFormat::Jpeg)),
        ("webp", file(large, ImageFormat::WebP)),
        ("avif", fixture("plain.avif")),
    ] {
        let kept = kept(name, file).await;
        assert_eq!(kept.dimensions(), (288, 144), "{name}");
        assert_corners(name, &kept);
    }
    let tall = kept("tall", file(corners(200, 1000), ImageFormat::Png)).await;
    assert_eq!(tall.dimensions(), (58, 288));
    let thin = kept("thin", file(corners(3000, 2), ImageFormat::Png)).await;
    assert_eq!(thin.dimensions(), (288, 1), "never no height at all");
}

#[tokio::test]
async fn f020_as2_1_grey_and_deep_pictures_are_read_too() {
    let deep = DynamicImage::from(corners(640, 320));
    for (name, picture) in [
        ("16 bits", DynamicImage::from(deep.to_rgb16())),
        ("16 bits with opacity", DynamicImage::from(deep.to_rgba16())),
    ] {
        assert_corners(name, &kept(name, file(picture, ImageFormat::Png)).await);
    }
    for format in [ImageFormat::Png, ImageFormat::Jpeg] {
        let grey = image::GrayImage::from_pixel(400, 400, image::Luma([90]));
        let kept = kept("grey", file(grey, format)).await;
        assert_near("grey", *kept.get_pixel(100, 100), [90; 3], 1.0);
    }
}

#[tokio::test]
async fn f020_as2_2_a_small_picture_keeps_its_size() {
    let small = kept("small", file(corners(100, 40), ImageFormat::Png)).await;
    assert_eq!(small, DynamicImage::from(corners(100, 40)).into_rgba8());
    let dot = kept("dot", file(corners(1, 1), ImageFormat::Png)).await;
    assert_eq!(dot.dimensions(), (1, 1));
}

#[tokio::test]
async fn f020_as2_3_an_svg_is_kept_byte_for_byte_with_a_webp_for_the_tablet() {
    let shapes = r##"viewBox="0 0 64 32"><rect width="64" height="32" fill="#dc1414"/>
        <path d="M32 0H64V16H32z" fill="#14b414"/><path d="M0 16H32V32H0z" fill="#1414dc"/>
        <path d="M32 16H64V32H32z" fill="#e6dc14"/>"##;
    let ns = r#"xmlns="http://www.w3.org/2000/svg""#;
    let prefixed = shapes
        .replace("<rect", "<s:rect")
        .replace("<path", "<s:path");
    for (name, svg) in [
        ("plain", format!("<svg {ns} {shapes}</svg>")),
        (
            "byte-order mark",
            format!("\u{feff}<svg {ns} {shapes}</svg>"),
        ),
        (
            "notes before it",
            format!("<?xml version=\"1.0\"?>\n<!-- <html> -->\n<svg {ns} {shapes}</svg>"),
        ),
        (
            "Illustrator",
            format!(
                "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
                 <!DOCTYPE svg PUBLIC \"-//W3C//DTD SVG 1.1//EN\" \"svg11.dtd\" [\n\
                 \t<!ENTITY ns_svg \"http://www.w3.org/2000/svg\">\n\
                 \t<!ENTITY ns_ai \"http://ns.adobe.com/AdobeIllustrator/10.0/\">\n]>\n\
                 <svg xmlns=\"&ns_svg;\" xmlns:i=\"&ns_ai;\" {shapes}</svg>"
            ),
        ),
        (
            "prefixed",
            format!("<s:svg xmlns:s=\"http://www.w3.org/2000/svg\" {prefixed}</s:svg>"),
        ),
        (
            "script and an address",
            format!(
                "<svg {ns} xmlns:x=\"http://www.w3.org/1999/xlink\" {shapes}\
                 <script>alert(1)</script>\
                 <image width=\"64\" height=\"32\" x:href=\"http://127.0.0.1:9/a.png\"/></svg>"
            ),
        ),
    ] {
        let drawn = drawn(name, &svg).await;
        assert_eq!(drawn.dimensions(), (288, 144), "{name}");
        assert_corners(name, &drawn);
    }
}

#[tokio::test]
async fn f020_as2_3_an_svg_without_a_view_box_or_with_a_picture_inside_is_drawn() {
    let ns = r#"xmlns="http://www.w3.org/2000/svg" xmlns:x="http://www.w3.org/1999/xlink""#;
    let sized = format!(r#"<svg {ns} width="30" height="60"><path d="M0 0H30V60H0z"/></svg>"#);
    let sized = drawn("only a size", &sized).await;
    assert_eq!(sized.dimensions(), (144, 288));
    assert_near("only a size", *sized.get_pixel(70, 140), [0; 3], 0.0);

    let photo = file(corners(64, 32), ImageFormat::Png);
    let inner = format!(
        r#"<svg {ns} viewBox="0 0 64 32"><image width="64" height="32" x:href="data:image/png,{}"/></svg>"#,
        percent(&photo)
    );
    assert_corners("a photo inside", &drawn("a photo inside", &inner).await);
    let outer = format!(
        r#"<svg {ns} viewBox="0 0 64 32"><image width="64" height="32" x:href="data:image/svg+xml,{}"/></svg>"#,
        percent(inner.as_bytes())
    );
    assert_corners("a drawing inside", &drawn("a drawing inside", &outer).await);
}

#[tokio::test]
async fn f020_as2_5_a_turned_picture_stands_upright() {
    // Held a quarter turn: number 6 says to turn it a quarter to the right.
    let sideways = image::imageops::rotate270(&corners(640, 320));
    for (name, file) in from_a_camera(&sideways, 6) {
        let kept = kept(name, file).await;
        assert_eq!(kept.dimensions(), (288, 144), "{name}");
        assert_corners(name, &kept);
    }
    let mirrored = image::imageops::flip_horizontal(&corners(640, 320));
    for (name, file) in from_a_camera(&mirrored, 2) {
        assert_corners(name, &kept(name, file).await);
    }
    for name in ["turned.avif", "mirrored.avif"] {
        let kept = kept(name, fixture(name)).await;
        assert_eq!(kept.dimensions(), (288, 144), "{name}");
        assert_corners(name, &kept);
    }
}

#[tokio::test]
async fn f020_as2_6_nothing_of_the_place_camera_or_name_is_kept() {
    let personal: [&[u8]; 3] = [b"14.60", b"WashCam", b"Mia"];
    let holds = |bytes: &[u8], word: &[u8]| bytes.windows(word.len()).any(|part| part == word);
    for (name, file) in from_a_camera(&corners(640, 320), 1) {
        assert!(personal.iter().all(|word| holds(&file, word)), "{name}");
        let made = made(name, file).await;
        assert!(
            !personal.iter().any(|word| holds(&made.picture, word)),
            "{name}"
        );
        assert!(!holds(&made.picture, b"EXIF"), "{name}");
    }
}

#[tokio::test]
async fn f020_as2_7_see_through_parts_stay_and_no_hidden_colour_shows_at_the_edge() {
    let disc = RgbaImage::from_fn(900, 900, |x, y| {
        let inside = x.abs_diff(450).pow(2) + y.abs_diff(450).pow(2) < 400 * 400;
        Rgba(if inside {
            [220, 20, 20, 255]
        } else {
            [20, 220, 20, 0]
        })
    });
    let deep = DynamicImage::from(DynamicImage::from(disc.clone()).into_rgba16());
    for (name, file) in [
        ("png", file(disc.clone(), ImageFormat::Png)),
        ("webp", file(disc, ImageFormat::WebP)),
        ("16 bits", file(deep, ImageFormat::Png)),
        ("avif", fixture("seethrough.avif")),
    ] {
        let kept = kept(name, file).await;
        let (width, height) = kept.dimensions();
        assert_eq!(kept.get_pixel(1, 1).0[3], 0, "{name}: see-through");
        assert_near(name, *kept.get_pixel(width / 2, height / 2), RED, 6.0);
        let mut edge = 0;
        for Rgba([red, green, _, opacity]) in kept.pixels() {
            if (32..255).contains(opacity) {
                edge += 1;
                assert!(
                    *green < 60 && *red > 180,
                    "{name}: {red} {green} at {opacity}"
                );
            }
        }
        assert!(edge > 100, "{name}: a soft edge");
    }
}

#[tokio::test]
async fn f020_wide_colours_come_out_as_they_were_meant() {
    // The patches of `pictures.py` by the published matrices of Display P3 and sRGB.
    let meant = [
        [214.9, 92.6, 31.0],
        [67.3, 151.9, 94.8],
        [64.5, 90.7, 186.2],
        [180.0; 3],
    ];
    for name in ["wide.jpg", "wide.avif", "wide-cicp.avif"] {
        let kept = kept(name, fixture(name)).await;
        for (patch, meant) in (0..).zip(meant) {
            let seen = kept.get_pixel(36 + 72 * patch, 72).0;
            for (seen, meant) in seen.into_iter().zip(meant) {
                let apart = (f64::from(seen) - meant).abs();
                assert!(apart <= 1.5, "{name}, patch {patch}: {seen} is not {meant}");
            }
        }
    }
}

#[tokio::test]
async fn f020_noise_with_noisy_opacity_is_still_light() {
    let mut state = 1_u32;
    let mut noise = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 24) as u8
    };
    let noisy = RgbaImage::from_fn(288, 288, |_, _| Rgba([noise(), noise(), noise(), noise()]));
    let kept = kept("noise", file(noisy, ImageFormat::Png)).await;
    assert!(kept.width() == kept.height() && kept.width() >= 144);
}

#[tokio::test]
async fn f020_the_first_frame_of_a_moving_picture_is_kept() {
    for name in ["moving.webp", "moving.png", "frames.avif"] {
        assert_corners(name, &kept(name, fixture(name)).await);
    }
}

fn percent(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("%{byte:02X}")).collect()
}
