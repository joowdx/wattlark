//! How light the kept icon is, how fast it is made, and that the shop's work goes on beside it
//! (020 SC-002, SC-004 and SC-007).

use crate::f003_common;
use crate::f020_owner;

use app::support::fake::channel_of;
use std::cell::Cell;
use std::io::Cursor;
use std::time::{Duration, Instant};

use app::actions::places::Place;
use app::actions::sale_payments::NewPayment;
use app::actions::sales::{self, NewLine, NewSale};
use app::actions::{Made, shifts};
use app::models::{Meter, Reading, Shift};
use app::support::shop_picture::{MAX_BYTES, PictureKind, make};
use app::support::{Money, now_ms};
use f003_common::{Pos, count, pos};
use f020_owner::{icon, save_icon, url};
use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ImageFormat, Rgb, RgbImage};
use laravel::testing::prelude::*;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use tempfile::TempDir;

thread_local! {
    /// Deleted when the test's thread ends.
    static DIR: TempDir = TempDir::new().unwrap();
}

/// An app on its own database file: in the usual test app, writers never meet.
fn on_its_own_file() -> Application {
    let file = DIR.with(|dir| dir.path().join("shop.db"));
    let url = format!(
        "sqlite://{}?mode=rwc&journal_mode=wal&synchronous=normal",
        file.display()
    );
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DATABASE_URL", url)
        .create()
}

/// Pixels without any order, the hardest to make light.
fn noise(width: u32, height: u32) -> RgbImage {
    let mut random = StdRng::seed_from_u64(20);
    let mut pixels = vec![0; (width * height * 3) as usize];
    random.fill(&mut pixels[..]);
    RgbImage::from_raw(width, height, pixels).unwrap()
}

/// Five pictures from a plain logo to noise, in the sizes owners have.
fn scenes() -> [RgbImage; 5] {
    [
        RgbImage::from_pixel(512, 512, Rgb([200, 30, 40])),
        RgbImage::from_fn(1200, 400, |x, y| {
            Rgb(if (x / 40 + y / 40) % 2 == 0 {
                [0; 3]
            } else {
                [250, 200, 0]
            })
        }),
        RgbImage::from_fn(1500, 2000, |x, y| Rgb([(x / 6) as u8, (y / 8) as u8, 120])),
        RgbImage::from_fn(900, 900, |x, y| {
            Rgb([(x * y / 97) as u8, (x ^ y) as u8, (x + y) as u8])
        }),
        noise(1000, 1000),
    ]
}

fn file(picture: &RgbImage, format: ImageFormat) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    DynamicImage::from(picture.clone())
        .write_to(&mut out, format)
        .unwrap();
    out.into_inner()
}

/// An SVG with `shapes` circles.
fn drawing(shapes: usize) -> Vec<u8> {
    let circles: String = (0..shapes)
        .map(|n| {
            format!(
                "<circle cx=\"{}\" cy=\"{}\" r=\"3\" fill=\"#c81e1e\"/>",
                n % 100,
                n / 100
            )
        })
        .collect();
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 100 100\">{circles}</svg>")
        .into_bytes()
}

/// As heavy a file as is taken: noise as a PNG, a few KB under 10 MB.
fn heaviest() -> Vec<u8> {
    let png = file(&noise(1860, 1860), ImageFormat::Png);
    assert!(
        (10_000_000..=MAX_BYTES).contains(&png.len()),
        "{}",
        png.len()
    );
    png
}

/// As many pixels as are taken: a photo of just under 50 megapixels.
fn largest() -> Vec<u8> {
    let photo = RgbImage::from_fn(8000, 6240, |x, y| {
        Rgb([(x / 32) as u8, (y / 25) as u8, ((x ^ y) / 40) as u8])
    });
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, 90)
        .encode_image(&photo)
        .unwrap();
    assert!(jpeg.len() <= MAX_BYTES, "{}", jpeg.len());
    jpeg
}

#[tokio::test]
async fn f020_sc002_every_kept_icon_is_light() {
    let mut pictures = Vec::new();
    for (n, scene) in scenes().iter().enumerate() {
        for format in [ImageFormat::Png, ImageFormat::Jpeg, ImageFormat::WebP] {
            pictures.push((format!("{format:?} {n}"), file(scene, format)));
        }
    }
    for name in [
        "plain",
        "wide",
        "wide-cicp",
        "turned",
        "mirrored",
        "seethrough",
    ] {
        let path = format!("tests/fixtures/shop-icons/{name}.avif");
        pictures.push((name.to_owned(), std::fs::read(path).unwrap()));
    }
    for shapes in [1, 10, 100, 1000, 3000] {
        pictures.push((format!("SVG {shapes}"), drawing(shapes)));
    }
    assert!(pictures.len() >= 20);

    for (name, picture) in pictures {
        let kept = make(picture)
            .await
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let most = match kept.kind {
            PictureKind::Svg => 200 * 1024,
            PictureKind::Webp => 100 * 1024,
        };
        assert!(kept.picture.len() <= most, "{name}: {}", kept.picture.len());
        if let Some(for_the_app) = kept.app_picture {
            assert!(
                for_the_app.len() <= 100 * 1024,
                "{name}: {}",
                for_the_app.len()
            );
        }
    }
}

#[laravel::test]
async fn f020_sc004_a_picture_of_10_mb_is_shown_within_5_seconds(app: Application) {
    let p = pos().await;
    for (name, picture) in [("heaviest", heaviest()), ("largest", largest())] {
        let start = Instant::now();
        save_icon(&app, &p, picture, &[])
            .await
            .missing("errors.icon");
        let saved = icon(&app, &p).await;
        app.get(url(&saved)).await.assert_ok();
        let took = start.elapsed();
        assert!(took < Duration::from_secs(5), "{name}: {took:?}");
    }
}

/// Stores readings without a pause, as many meters together do, until dropped.
async fn keep_recording(meter: &Meter, stored: &Cell<i64>) {
    for ts_ms in now_ms()..=i64::MAX {
        let reading = Reading {
            channel_id: channel_of(meter.id, 1),
            ts_ms,
            shop_id: meter.shop_id,
            machine_id: None,
            power_w: 1.5,
            voltage_v: None,
            current_a: None,
            relay_on: Some(true),
        };
        reading.record().await.unwrap();
        stored.set(stored.get() + 1);
    }
}

/// Sells without a pause, and keeps how long each sale took, until dropped.
async fn keep_selling(
    p: &Pos,
    shift: &Shift,
    name: &str,
    took: &std::cell::RefCell<Vec<Duration>>,
) {
    let mut n = 0;
    loop {
        let sale = NewSale {
            submit_key: format!("submit-key-{name}-{n:06}"),
            payment: NewPayment::Cash,
            lines: vec![NewLine {
                item_id: p.detergent.id,
                quantity: 1,
                shown_minor: 1_500,
                parts: Vec::new(),
                asked: None,
                taken: Default::default(),
                add_ons: Vec::new(),
            }],
            order_number: None,
            name: None,
        };
        let start = Instant::now();
        sales::record(&p.ana, Place::Shift(shift), sale, None, &Made::now())
            .await
            .unwrap();
        took.borrow_mut().push(start.elapsed());
        n += 1;
    }
}

fn median(took: &std::cell::RefCell<Vec<Duration>>) -> Duration {
    let mut took = took.borrow().clone();
    took.sort();
    assert!(took.len() >= 5, "only {} sales", took.len());
    took[took.len() / 2]
}

#[laravel::test(app = on_its_own_file)]
async fn f020_sc007_sales_and_readings_go_on_beside_the_largest_picture(app: Application) {
    app.command("migrate --force").await.assert_successful();
    let p = pos().await;
    let meter = Meter::factory()
        .with_channels(1)
        .recycle(&p.shop)
        .create()
        .await
        .unwrap();
    let shift = shifts::open(&p.ana, p.shop.id, Money(0), None, &Made::now())
        .await
        .unwrap();
    let picture = largest();
    let (stored, usual, beside) = (Cell::new(0), Default::default(), Default::default());

    tokio::select! {
        () = keep_recording(&meter, &stored) => unreachable!("the writer never ends"),
        () = async {
            tokio::select! {
                () = keep_selling(&p, &shift, "usual", &usual) => {}
                () = tokio::time::sleep(Duration::from_secs(1)) => {}
            }
            tokio::select! {
                () = keep_selling(&p, &shift, "beside", &beside) => {}
                page = save_icon(&app, &p, picture, &[]) => { page.missing("errors.icon"); }
            }
        } => {}
    }

    assert_eq!(count("shop_icons").await, 1);
    let kept = count("readings").await;
    assert!(kept >= stored.get(), "{kept} of {} readings", stored.get());
    let sold = (usual.borrow().len() + beside.borrow().len()) as i64;
    assert!(count("sales").await >= sold);
    let (usual, slowest) = (median(&usual), *beside.borrow().iter().max().unwrap());
    let beside = median(&beside);
    assert!(
        beside <= usual + Duration::from_millis(100),
        "{beside:?}, usually {usual:?}"
    );
    assert!(slowest < Duration::from_secs(1), "{slowest:?}");
}
