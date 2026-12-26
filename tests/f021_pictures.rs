//! The two sizes of a photo of what a customer left (spec 021, FR-024 and FR-026), on the module
//! alone. Files our libraries cannot write are in `tests/fixtures/shop-icons`.

#[path = "f021_common/photos.rs"]
mod photos;

use std::time::Duration;

use app::support::pictures::photo::{light, small};
use app::support::pictures::{MAX_BYTES, PictureRefusal};
use image::{DynamicImage, GenericImageView, ImageFormat, RgbImage, Rgba, RgbaImage};
use photos::{
    BLUE, DEVICE, GREEN, PLACE, RED, YELLOW, camera_photo, corners, file, light_photo, noise,
};

const KB: usize = 1024;

fn opened(photo: &[u8]) -> DynamicImage {
    image::load_from_memory_with_format(photo, ImageFormat::Jpeg).unwrap()
}

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(format!("tests/fixtures/shop-icons/{name}")).unwrap()
}

fn holds(file: &[u8], text: &str) -> bool {
    file.windows(text.len()).any(|part| part == text.as_bytes())
}

fn assert_corners(photo: &DynamicImage, expected: [[u8; 3]; 4]) {
    let (width, height) = photo.dimensions();
    let at = |x: u32, y: u32| photo.get_pixel(width * x / 4, height * y / 4).0;
    let found = [at(1, 1), at(3, 1), at(1, 3), at(3, 3)];
    for (found, expected) in found.iter().zip(expected) {
        let near = found.iter().zip(expected).all(|(a, b)| a.abs_diff(b) < 12);
        assert!(near, "{found:?} is not {expected:?}");
    }
}

#[tokio::test]
async fn f021_as2_9_a_photo_keeps_nothing_of_the_place_and_the_device() {
    let taken = camera_photo(&corners(2400, 1800), 1);
    assert!(holds(&taken, DEVICE) && holds(&taken, PLACE));

    let large = light(taken).await.unwrap();
    let small = small(large.clone()).await.unwrap();

    for photo in [&large, &small] {
        assert!(!holds(photo, DEVICE) && !holds(photo, PLACE) && !holds(photo, "Exif"));
    }
}

#[tokio::test]
async fn f021_as2_9_a_photo_is_made_small_enough_and_never_larger() {
    for (taken, large_size, small_size) in [
        ((2400, 1800), (1600, 1200), (192, 144)),
        ((900, 3200), (450, 1600), (54, 192)),
        ((300, 200), (300, 200), (192, 128)),
        ((90, 60), (90, 60), (90, 60)),
    ] {
        let photo = camera_photo(&corners(taken.0, taken.1), 1);
        let large = light(photo).await.unwrap();
        let small = small(large.clone()).await.unwrap();
        assert_eq!(opened(&large).dimensions(), large_size, "{taken:?}");
        assert_eq!(opened(&small).dimensions(), small_size, "{taken:?}");
        assert!(large.len() <= 300 * KB && small.len() <= 20 * KB);
    }
}

#[tokio::test]
async fn f021_as2_9_a_noisy_photo_is_light_too() {
    let large = light(file(noise(2000, 1500), ImageFormat::Png)).await;
    let large = large.unwrap();
    assert!(large.len() <= 300 * KB, "{}", large.len());
    let small = small(large).await.unwrap();
    assert!(small.len() <= 20 * KB, "{}", small.len());
}

#[tokio::test]
async fn f021_as2_9_a_photo_stands_upright() {
    let sideways = camera_photo(&corners(400, 300), 6);
    let large = light(sideways).await.unwrap();
    let small = small(large.clone()).await.unwrap();
    assert_eq!(opened(&large).dimensions(), (300, 400));
    for photo in [large, small] {
        assert_corners(&opened(&photo), [BLUE, RED, YELLOW, GREEN]);
    }
}

#[tokio::test]
async fn f021_as2_9_what_can_be_seen_through_is_white() {
    let clear = RgbaImage::from_pixel(40, 40, Rgba([200, 0, 0, 0]));
    let large = light(file(clear, ImageFormat::Png)).await.unwrap();
    assert_corners(&opened(&large), [[255; 3]; 4]);
}

#[tokio::test]
async fn f021_as2_9_the_usual_kinds_of_photo_are_taken() {
    let picture = corners(320, 240);
    for (name, photo) in [
        ("JPEG", file(picture.clone(), ImageFormat::Jpeg)),
        ("PNG", file(picture.clone(), ImageFormat::Png)),
        ("WebP", file(picture, ImageFormat::WebP)),
        ("AVIF", fixture("plain.avif")),
    ] {
        let large = light(photo).await;
        assert!(
            large.is_ok_and(|large| large.starts_with(&[0xFF, 0xD8])),
            "{name}"
        );
    }
}

#[tokio::test]
async fn f021_as2_9_a_file_that_is_no_photo_is_refused_with_the_reason() {
    let photo = light_photo(300, 200);
    let drawing = br#"<svg xmlns="http://www.w3.org/2000/svg"><rect width="9" height="9"/></svg>"#;
    let wide = file(image::GrayImage::new(8_500, 6_000), ImageFormat::Png);
    for (file, words) in [
        (drawing.to_vec(), "Choose a photo. An SVG is a drawing."),
        (
            b"shoes, brown, size 42".to_vec(),
            "This kind of file cannot be used. Choose a JPEG, PNG, WebP or AVIF.",
        ),
        (
            photo[..photo.len() / 2].to_vec(),
            "This picture cannot be read. Try another file.",
        ),
        (
            wide,
            "This picture is over 50 megapixels. Export a smaller one.",
        ),
        (
            vec![0xFF; MAX_BYTES + 1],
            "This picture is over 10 MB. Export a smaller one.",
        ),
    ] {
        let refusal: PictureRefusal = light(file).await.unwrap_err();
        assert_eq!(refusal.to_string(), words);
    }
}

#[tokio::test]
async fn f021_as2_9_only_a_light_photo_has_a_small_one() {
    let heavy = file(noise(1200, 1200), ImageFormat::Jpeg);
    assert!(heavy.len() > 300 * KB);
    for (name, photo) in [
        ("a PNG", file(corners(300, 200), ImageFormat::Png)),
        ("too heavy", heavy),
        ("too wide", light_photo(1601, 40)),
        ("cut", light_photo(300, 200)[..900].to_vec()),
        ("empty", Vec::new()),
    ] {
        assert!(small(photo).await.is_none(), "{name}");
    }
    assert!(small(light_photo(1600, 1200)).await.is_some());
}

#[tokio::test]
async fn f021_as2_9_the_largest_photo_does_not_take_long() {
    let photo = file(RgbImage::new(8_000, 6_000), ImageFormat::Jpeg);
    let start = std::time::Instant::now();
    light(photo).await.unwrap();
    assert!(
        start.elapsed() < Duration::from_secs(10),
        "{:?}",
        start.elapsed()
    );
}
