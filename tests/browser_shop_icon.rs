//! The shop's own icon in a real browser (020 US1, US2): choosing, seeing, saving and removing it,
//! how it stands in its square, and an SVG made to do harm.

use crate::browser_common;

use std::io::Cursor;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use browser_common::*;
use chromiumoxide::cdp::browser_protocol::network::{
    BlockPattern, ClearBrowserCookiesParams, SetBlockedUrLsParams,
};
use chromiumoxide::cdp::browser_protocol::page::{
    AddScriptToEvaluateOnNewDocumentParams, CaptureScreenshotFormat,
};
use image::{ImageFormat, Rgba, RgbaImage};
use laravel::testing::prelude::*;
use serde_json::json;

const ICONS: &str = "SELECT count(*) FROM shop_icons";
/// The saves that changed the icon or its background; the seed changes the shop's settings too.
const HISTORY: &str = "SELECT count(*) FROM audit_log WHERE entity = 'shop' AND action = 'update' AND CAST(data AS TEXT) LIKE '%\"icon%'";
/// The icon beside the shop's name, in the side panel.
const IN_PANEL: &str = "document.querySelector('aside img[src*=\"/icon/\"]')";
/// The pictures of the preview: one only chosen, or the saved one.
const PREVIEW: &str = "[...document.querySelectorAll('main form img')]";
const RED: [u8; 3] = [200, 30, 30];

fn png(picture: &RgbaImage) -> Vec<u8> {
    let mut file = Cursor::new(Vec::new());
    picture.write_to(&mut file, ImageFormat::Png).unwrap();
    file.into_inner()
}

/// A red disc on nothing, as wide and high as asked.
fn disc(width: u32, height: u32) -> Vec<u8> {
    let half = (f64::from(width) / 2.0, f64::from(height) / 2.0);
    png(&RgbaImage::from_fn(width, height, |x, y| {
        let far =
            ((f64::from(x) + 0.5 - half.0) / half.0).hypot((f64::from(y) + 0.5 - half.1) / half.1);
        if far <= 1.0 {
            Rgba([RED[0], RED[1], RED[2], 255])
        } else {
            // Green that must never be seen: these pixels are see-through.
            Rgba([0, 255, 0, 0])
        }
    }))
}

/// Gives the form's file field a file, as the browser's own file window would.
async fn choose(tab: &Tab, name: &str, mime: &str, bytes: &[u8]) {
    let file = q("main input[type=file]");
    tab.must(format!("{file} !== null"), "no field for the icon")
        .await;
    tab.js(format!(
        "(() => {{ const files = new DataTransfer();
           files.items.add(new File([new Uint8Array({})], {name:?}, {{ type: {mime:?} }}));
           {file}.files = files.files;
           {file}.dispatchEvent(new Event('change', {{ bubbles: true }})); }})()",
        json!(bytes)
    ))
    .await;
}

async fn save(tab: &Tab) {
    tab.click(&button("main", "Save the settings")).await;
}

/// Chooses a file, saves it, and waits until it stands in the side panel in the place of `before`.
async fn give_icon(tab: &Tab, name: &str, mime: &str, bytes: &[u8]) -> String {
    let before = tab.js(format!("{IN_PANEL}?.src ?? ''")).await;
    choose(tab, name, mime, bytes).await;
    tab.must(says("Not saved yet."), "the choice is not shown")
        .await;
    save(tab).await;
    tab.must(
        format!(
            "{IN_PANEL}?.complete && {IN_PANEL}.naturalWidth > 0 && {IN_PANEL}.src !== {before}"
        ),
        "the icon is not beside the name",
    )
    .await;
    tab.js(format!("{IN_PANEL}.src"))
        .await
        .as_str()
        .unwrap()
        .to_owned()
}

fn says(words: &str) -> String {
    format!("document.querySelector('main').innerText.includes({words:?})")
}

async fn background(tab: &Tab, name: &str) {
    tab.click(&format!(
        "[...document.querySelectorAll('main form [data-slot=toggle-group-item]')].find(e => e.textContent.trim() === {name:?})"
    ))
    .await;
}

/// What `el` looks like on the screen.
async fn seen(tab: &Tab, el: &str) -> RgbaImage {
    tab.js(format!("{el}.scrollIntoView({{ block: 'center' }})"))
        .await;
    tab.js(format!("{el}.setAttribute('data-seen', '')")).await;
    let found = tab.page.find_element("[data-seen]").await.unwrap();
    let shot = found
        .screenshot(CaptureScreenshotFormat::Png)
        .await
        .unwrap();
    tab.js("document.querySelector('[data-seen]').removeAttribute('data-seen')")
        .await;
    image::load_from_memory(&shot).unwrap().to_rgba8()
}

fn near(pixel: &Rgba<u8>, colour: [u8; 3]) -> bool {
    pixel.0.iter().zip(colour).all(|(a, b)| a.abs_diff(b) <= 24)
}

/// Red, or red blended with the ground at the edge of the picture.
fn reddish(pixel: &Rgba<u8>) -> bool {
    pixel.0[0].saturating_sub(pixel.0[1]) > 50
}

struct Page<'a> {
    tab: &'a Tab,
    settings: String,
    status: String,
}

async fn on_settings<'a>(tab: &'a Tab, f: &Fixture) -> Page<'a> {
    let settings = format!("/shops/{}/settings", f.shop);
    tab.sign_in(&settings).await;
    Page {
        tab,
        settings,
        status: format!("/shops/{}/status", f.shop),
    }
}

#[laravel::test(app = browser_common::create)]
async fn f020_as1_3_the_owner_adds_changes_and_removes_the_icon(app: Application) {
    let Some(chrome) = chrome("f020_as1_3").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    let page = on_settings(&tab, &f).await;
    tab.must(
        says("No icon yet. Wattlark's is shown."),
        "no word that there is none",
    )
    .await;
    let foot = "[...document.querySelectorAll('aside *')].some(e => e.children.length === 0 && e.textContent.trim() === 'Wattlark')";
    assert_eq!(
        tab.js(foot).await,
        false,
        "Wattlark is named without an icon"
    );

    // AS1-2: it is seen before it is saved, large and small.
    choose(&tab, "logo.png", "image/png", &disc(600, 600)).await;
    tab.must(says("Not saved yet."), "not said").await;
    let sizes = format!(
        "{PREVIEW}.map(i => i.src.startsWith('data:') && Math.round(i.parentElement.getBoundingClientRect().width))"
    );
    assert_eq!(tab.js(sizes).await, json!([96, 36]));
    assert_eq!(
        tab.js(format!("{IN_PANEL} === null")).await,
        true,
        "shown before it was saved"
    );
    assert_eq!(eventually(ICONS, 0).await, 0);

    // AS1-3, AS1-9: here and on every page after it.
    save(&tab).await;
    tab.must(
        format!("{IN_PANEL}?.naturalWidth > 0"),
        "not beside the name",
    )
    .await;
    assert_eq!(tab.js(foot).await, true, "Wattlark is not at the foot");
    let first = tab.js(format!("{IN_PANEL}.src")).await;
    tab.open(&page.status).await;
    assert_eq!(tab.js(format!("{IN_PANEL}.src")).await, first);
    assert_eq!(
        tab.js(format!("{IN_PANEL}.alt")).await,
        "",
        "told beside the name"
    );

    // AS1-4
    tab.open(&page.settings).await;
    let second = give_icon(&tab, "new.png", "image/png", &disc(400, 200)).await;
    assert_ne!(json!(second), first);

    // AS1-10: the choice of what is behind it, at once here and everywhere after saving.
    background(&tab, "Black").await;
    let ground = |el: &str| format!("getComputedStyle({el}.parentElement).backgroundColor");
    let preview = format!("{PREVIEW}[0]");
    tab.must(
        format!("{} === 'rgb(0, 0, 0)'", ground(&preview)),
        "the preview is not black",
    )
    .await;
    assert_eq!(tab.js(ground(IN_PANEL)).await, "rgb(255, 255, 255)");
    save(&tab).await;
    tab.must(
        format!("{} === 'rgb(0, 0, 0)'", ground(IN_PANEL)),
        "not black after saving",
    )
    .await;

    // AS1-11
    background(&tab, "Transparent").await;
    tab.must(
        format!("{PREVIEW}.length === 3"),
        "not on the payment card's white",
    )
    .await;
    save(&tab).await;
    tab.must(
        format!("{} === 'rgba(0, 0, 0, 0)'", ground(IN_PANEL)),
        "not transparent",
    )
    .await;

    // AS1-5
    tab.click(&button("main", "Remove")).await;
    tab.must(says("Not saved yet."), "the removal is not said")
        .await;
    assert_eq!(eventually(ICONS, 1).await, 1, "removed before saving");
    save(&tab).await;
    tab.must(format!("{IN_PANEL} === null"), "still beside the name")
        .await;
    tab.must(
        says("No icon yet. Wattlark's is shown."),
        "still in the form",
    )
    .await;
    assert_eq!(eventually(ICONS, 0).await, 0);
    assert_eq!(tab.js(foot).await, false);
    assert_eq!(eventually(HISTORY, 5).await, 5);
    assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");
    assert_eq!(tab.failed_loads().await, json!([]));
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f020_as1_6_leaving_without_saving_changes_nothing(app: Application) {
    let Some(chrome) = chrome("f020_as1_6").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    let page = on_settings(&tab, &f).await;
    let saved = give_icon(&tab, "logo.png", "image/png", &disc(300, 300)).await;

    choose(&tab, "other.png", "image/png", &disc(100, 300)).await;
    tab.must(says("Not saved yet."), "not chosen").await;
    tab.open(&page.status).await;
    assert_eq!(tab.js(format!("{IN_PANEL}.src")).await, saved.as_str());

    tab.open(&page.settings).await;
    tab.click(&button("main", "Remove")).await;
    tab.must(says("Not saved yet."), "not removed").await;
    tab.open(&page.status).await;
    assert_eq!(tab.js(format!("{IN_PANEL}.src")).await, saved.as_str());
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f020_as1_7_a_refusal_stands_beside_the_field_and_keeps_the_rest(app: Application) {
    let Some(chrome) = chrome("f020_as1_7").await else {
        return;
    };
    let axe = axe_source();
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    let page = on_settings(&tab, &f).await;
    choose(&tab, "logo.png", "image/png", &disc(300, 300)).await;
    save(&tab).await;
    assert_eq!(eventually(ICONS, 1).await, 1);
    tab.must(says("As it is shown, large and small."), "not saved")
        .await;

    tab.fill("#settings-name", "Bula Laundry").await;
    choose(
        &tab,
        "menu.pdf",
        "application/pdf",
        b"%PDF-1.7 not a picture",
    )
    .await;
    save(&tab).await;
    tab.must(
        says("This kind of file cannot be used. Choose an SVG, PNG, JPEG, WebP or AVIF."),
        "no reason",
    )
    .await;
    assert_eq!(
        tab.js("document.querySelector('#settings-name').value")
            .await,
        "Bula Laundry"
    );
    assert_eq!(eventually(ICONS, 1).await, 1, "the present icon went");
    tab.fits(&page.settings, PHONE.0).await;
    tab.axe_clean(&page.settings, &axe).await;
    assert_eq!(tab.small_targets().await, json!([]));

    // A file over the limit is refused as soon as it is chosen.
    tab.js(format!(
        "(() => {{ const files = new DataTransfer(); const file = {};
           files.items.add(new File([new Uint8Array(10 * 1024 * 1024 + 1)], 'big.png', {{ type: 'image/png' }}));
           file.files = files.files; file.dispatchEvent(new Event('change', {{ bubbles: true }})); }})()",
        q("main input[type=file]")
    ))
    .await;
    tab.must(
        says("This picture is over 10 MB. Export a smaller one."),
        "not refused at once",
    )
    .await;
    chrome.close().await;
}

/// AS2-7, AS2-8: whole and centred, on the background picked, with nothing of what was hidden.
#[laravel::test(app = browser_common::create)]
async fn f020_as2_8_any_shape_stands_whole_on_its_background(app: Application) {
    let Some(chrome) = chrome("f020_as2_8").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    on_settings(&tab, &f).await;
    let wide_svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="400" height="100"><ellipse cx="200" cy="50" rx="200" ry="50" fill="#c81e1e"/></svg>"##;
    let wide = disc(1200, 300);
    let round = disc(500, 500);
    for (name, mime, bytes, high) in [
        ("round.png", "image/png", round.as_slice(), 1.0),
        ("wide.png", "image/png", wide.as_slice(), 0.25),
        ("wide.svg", "image/svg+xml", wide_svg.as_slice(), 0.25),
    ] {
        give_icon(&tab, name, mime, bytes).await;
        for (pick, ground) in [("White", [255, 255, 255]), ("Black", [0, 0, 0])] {
            background(&tab, pick).await;
            for square in [
                format!("{PREVIEW}[0].parentElement"),
                format!("{PREVIEW}[1].parentElement"),
            ] {
                let shot = seen(&tab, &square).await;
                let what = format!("{name} on {pick}, {} px", shot.width());
                let red: Vec<(u32, u32)> = shot
                    .enumerate_pixels()
                    .filter(|(_, _, p)| reddish(p))
                    .map(|(x, y, _)| (x, y))
                    .collect();
                let (left, right) = (
                    red.iter()
                        .map(|p| p.0)
                        .min()
                        .unwrap_or_else(|| panic!("{what}: not seen")),
                    red.iter().map(|p| p.0).max().unwrap(),
                );
                let (top, bottom) = (
                    red.iter().map(|p| p.1).min().unwrap(),
                    red.iter().map(|p| p.1).max().unwrap(),
                );
                let side = f64::from(shot.width());
                let (w, h) = (f64::from(right - left + 1), f64::from(bottom - top + 1));
                assert!((w / side - 0.86).abs() < 0.07, "{what}: {w} wide");
                assert!((h / w - high).abs() < 0.09, "{what}: {w} by {h}");
                assert!(
                    (f64::from(left + right + 1) - side).abs() <= 2.0,
                    "{what}: not centred"
                );
                assert!(
                    (f64::from(top + bottom + 1) - side).abs() <= 2.0,
                    "{what}: not centred"
                );
                let clean = shot.enumerate_pixels().all(|(_, _, p)| {
                    // Between the red and the ground, green never rises above both.
                    p.0[1] <= RED[1].max(ground[1]).saturating_add(24)
                });
                assert!(clean, "{what}: a colour that was hidden is seen");
                let middle = shot.width() / 2;
                assert!(
                    near(shot.get_pixel(middle, 1), ground),
                    "{what}: another ground"
                );
            }
        }
    }
    chrome.close().await;
}

/// AS2-9: nothing in an SVG runs or is fetched, on a page or at its own address.
#[laravel::test(app = browser_common::create)]
async fn f020_as2_9_an_svg_made_to_do_harm_does_none(app: Application) {
    let Some(chrome) = chrome("f020_as2_9").await else {
        return;
    };
    let elsewhere = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let there = format!("http://{}", elsewhere.local_addr().unwrap());
    let asked = Arc::new(AtomicUsize::new(0));
    let count = asked.clone();
    tokio::spawn(async move {
        while elsewhere.accept().await.is_ok() {
            count.fetch_add(1, Ordering::SeqCst);
        }
    });
    let evil = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 100 100" onload="document.documentElement.setAttribute('data-ran','')">
<style>@import url("{there}/a.css"); @font-face {{ font-family: x; src: url("{there}/x.woff2"); }} rect {{ fill: #c81e1e; }}</style>
<script>document.documentElement.setAttribute('data-ran',''); fetch("{there}/s");</script>
<script href="{there}/s.js"/>
<rect width="100" height="100"/>
<image href="{there}/i.png" width="10" height="10"/>
<use xlink:href="{there}/u.svg#a"/>
<a href="{there}/l"><rect width="20" height="20"/></a>
</svg>"##
    );
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    let page = on_settings(&tab, &f).await;
    let address = give_icon(&tab, "evil.svg", "image/svg+xml", evil.as_bytes()).await;
    tab.open(&page.status).await;
    tab.must(format!("{IN_PANEL}?.naturalWidth > 0"), "not shown")
        .await;

    tab.js(format!("location.href = {address:?}")).await;
    tab.must(
        "document.documentElement.localName === 'svg' && document.readyState === 'complete'",
        "its own address did not open",
    )
    .await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(
        tab.js("document.documentElement.hasAttribute('data-ran')")
            .await,
        false,
        "a script ran"
    );
    assert_eq!(asked.load(Ordering::SeqCst), 0, "something was fetched");
    chrome.close().await;
}

/// The square is held while the picture is away, and the browser does not ask for it twice.
#[laravel::test(app = browser_common::create)]
async fn f020_as2_4_the_square_is_held_and_the_picture_asked_for_once(app: Application) {
    let Some(chrome) = chrome("f020_as2_4").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    let page = on_settings(&tab, &f).await;
    let address = give_icon(&tab, "logo.png", "image/png", &disc(600, 600)).await;

    tab.open(&page.status).await;
    tab.open(&page.status).await;
    let sent = "performance.getEntriesByType('resource').filter(e => e.name.includes('/icon/')).map(e => e.transferSize)";
    assert_eq!(tab.js(sent).await, json!([0]), "asked for again");
    let boxes = "[...document.querySelectorAll('aside a, aside span, main h1')].map(e => { const b = e.getBoundingClientRect(); return [b.x, b.y, b.width, b.height].map(Math.round); })";
    let with = tab.js(boxes).await;

    let other = chrome.tab(&server, DESKTOP).await;
    other
        .page
        .execute(
            SetBlockedUrLsParams::builder()
                .url_pattern(BlockPattern::new("*://*:*/shops/*/icon/*".to_owned(), true))
                .build(),
        )
        .await
        .expect("block the icon");
    other.open(&page.status).await;
    other
        .must(
            format!("{IN_PANEL} !== null && {IN_PANEL}.complete"),
            "no icon asked for",
        )
        .await;
    assert_eq!(
        other.js(format!("{IN_PANEL}.naturalWidth")).await,
        0,
        "it did load: {address}"
    );
    assert_eq!(other.js(boxes).await, with, "something moved");
    chrome.close().await;
}

/// SC-005: a page is ready no later with an icon than without one, within 100 ms.
#[laravel::test(app = browser_common::create)]
async fn f020_sc005_a_page_is_as_quick_with_an_icon(app: Application) {
    let Some(chrome) = chrome("f020_sc005").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    let page = on_settings(&tab, &f).await;
    tab.page
        .execute(AddScriptToEvaluateOnNewDocumentParams::new(
            "new MutationObserver((_, seen) => { if (document.querySelector('main h1')) {
                 seen.disconnect(); window.readyAt = performance.now(); } })
               .observe(document, { childList: true, subtree: true });",
        ))
        .await
        .unwrap();
    let without = ready(&page).await;
    tab.open(&page.settings).await;
    choose(&tab, "logo.png", "image/png", &disc(2000, 2000)).await;
    save(&tab).await;
    assert_eq!(eventually(ICONS, 1).await, 1);
    let with = ready(&page).await;
    eprintln!("SC-005: {without:.0} ms without an icon, {with:.0} ms with one");
    assert!(
        with <= without + 100.0,
        "{with:.0} ms against {without:.0} ms"
    );
    chrome.close().await;
}

/// The middle of five times Status took to be ready, in milliseconds.
async fn ready(page: &Page<'_>) -> f64 {
    let mut times = Vec::new();
    for _ in 0..5 {
        page.tab.open(&page.status).await;
        times.push(
            page.tab
                .js("window.readyAt")
                .await
                .as_f64()
                .expect("a time"),
        );
    }
    times.sort_by(f64::total_cmp);
    times[2]
}

/// The Shop page with an icon saved, chosen and refused, and the sign-in page with it, at three
/// widths in every highlight (011 SC-007).
#[laravel::test(app = browser_common::create)]
async fn f020_the_icon_reads_well_at_three_widths_in_every_highlight(app: Application) {
    let Some(chrome) = chrome("f020_a11y").await else {
        return;
    };
    let axe = axe_source();
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    let page = on_settings(&tab, &f).await;
    give_icon(&tab, "logo.png", "image/png", &disc(600, 600)).await;

    for accent in ["green", "amber", "sky"] {
        let highlight = format!("document.cookie = 'accent={accent}; Path=/'");
        tab.js(highlight).await;
        for (width, height) in [PHONE, TABLET, DESKTOP] {
            let reads_well = async |state: &str| {
                let at = format!("{state} at {width} in {accent}");
                tab.still().await;
                tab.fits(&page.settings, width).await;
                tab.axe_clean(&at, &axe).await;
                assert_eq!(tab.small_targets().await, json!([]), "{at}");
            };
            tab.resize(width, height).await;
            tab.open(&page.settings).await;
            let shown = tab.js("document.documentElement.dataset.accent").await;
            assert_eq!(shown, accent);
            reads_well("saved").await;
            background(&tab, "Transparent").await;
            choose(&tab, "wide.png", "image/png", &disc(600, 200)).await;
            tab.must(says("Not saved yet."), "the choice is not shown")
                .await;
            reads_well("chosen").await;
            choose(&tab, "notes.png", "image/png", b"not a picture").await;
            save(&tab).await;
            tab.must(says("This kind of file cannot be used."), "not refused")
                .await;
            reads_well("refused").await;
        }
    }

    tab.page
        .execute(ClearBrowserCookiesParams::default())
        .await
        .unwrap();
    for (width, height) in [PHONE, TABLET, DESKTOP] {
        tab.resize(width, height).await;
        tab.open("/login").await;
        assert_eq!(tab.js("location.pathname").await, "/login");
        tab.must(
            "document.querySelector('img[src*=\"/icon/\"]')?.complete",
            "the shop's icon is not on the sign-in page",
        )
        .await;
        tab.fits("/login", width).await;
        tab.axe_clean("/login", &axe).await;
        assert_eq!(tab.small_targets().await, json!([]), "/login at {width}");
    }
    chrome.close().await;
}
