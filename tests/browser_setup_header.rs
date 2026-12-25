//! 019 User Story 1 in a real browser: the seven pages of Setup share one header, so their tabs never
//! move, whatever is in the shop and however wide the window is.

mod browser_common;

use app::actions::accounts;
use app::models::AccountStatus;
use browser_common::*;
use chromiumoxide::cdp::browser_protocol::accessibility::GetFullAxTreeParams;
use laravel::str::Uuid;
use laravel::testing::prelude::*;

const SIZES: [(i64, i64); 3] = [PHONE, TABLET, DESKTOP];

/// Opens each page of Setup and says where its tabs stand; they must stand the same on all seven.
async fn same_tabs(tab: &Tab, shop: Uuid, when: &str) -> serde_json::Value {
    let mut first = None;
    for (name, path) in setup_pages(shop) {
        tab.open(&path).await;
        let here = where_the_tabs_stand(tab).await;
        assert_ne!(here, json!([]), "{name} has no tabs, {when}");
        let first = first.get_or_insert_with(|| here.clone());
        assert_eq!(&here, first, "the tabs moved on {name}, {when}");
    }
    first.expect("seven pages")
}

/// AS1-1 and AS1-3, SC-001: the tabs stand at the same pixel and in the same order on every page, in
/// a full shop and in a new one, at three widths.
#[laravel::test(app = browser_common::create)]
async fn f019_sc001_the_tabs_never_move(app: Application) {
    let Some(chrome) = chrome("f019_sc001").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let full = a_full_shop(&t).await.shop;
    let empty = an_empty_shop(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{full}/machines")).await;

    for (width, height) in SIZES {
        tab.resize(width, height).await;
        let in_full = same_tabs(&tab, full, &format!("full, {width} px")).await;
        let in_empty = same_tabs(&tab, empty, &format!("empty, {width} px")).await;
        assert_eq!(in_empty, in_full, "f019_as1_3 at {width} px");
    }
    chrome.close().await;
}

/// AS1-1: a warning above the page pushes every page down by the same.
#[laravel::test(app = browser_common::create)]
async fn f019_as1_1_the_tabs_never_move_below_a_warning(app: Application) {
    let Some(chrome) = chrome("f019_as1_1").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    // No plug signs in with it, so nothing takes the refusal back.
    let account = t
        .create_account(f.shop, "refused@example.com", TAPO_PASSWORD)
        .await;
    accounts::change_status(account, AccountStatus::NeedsPassword, "auth_failed")
        .await
        .unwrap();
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{}/machines", f.shop)).await;
    tab.must(
        "document.body.innerText.includes('refused@example.com')",
        "no warning about the password",
    )
    .await;

    for (width, height) in SIZES {
        tab.resize(width, height).await;
        same_tabs(&tab, f.shop, &format!("below a warning, {width} px")).await;
    }
    chrome.close().await;
}

/// AS1-3: the header of an empty list is as tall as that of a full one.
#[laravel::test(app = browser_common::create)]
async fn f019_as1_3_the_header_is_as_tall_with_an_empty_list(app: Application) {
    let Some(chrome) = chrome("f019_as1_3").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let full = a_full_shop(&t).await.shop;
    let empty = an_empty_shop(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&format!("/shops/{full}/machines")).await;

    let header = "(() => {
        const header = document.querySelector('[data-part=header]');
        return [header.offsetHeight, header.querySelector('[data-setup-picture]').offsetHeight];
    })()";
    for (width, height) in SIZES {
        tab.resize(width, height).await;
        for ((name, path), (_, new)) in setup_pages(full).into_iter().zip(setup_pages(empty)) {
            tab.open(&path).await;
            let in_full = tab.js(header).await;
            tab.open(&new).await;
            assert_eq!(tab.js(header).await, in_full, "{name} at {width} px");
        }
    }
    chrome.close().await;
}

/// AS1-4: on a phone each of the two lines is one line, and a long one ends in "…".
#[laravel::test(app = browser_common::create)]
async fn f019_as1_4_each_line_is_one_line_on_a_phone(app: Application) {
    let Some(chrome) = chrome("f019_as1_4").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = a_full_shop(&t).await;
    let long = "Liza's Laundry and Dry Cleaning on the Corner of Main Street".to_owned();
    assert_eq!(long.chars().count(), 60);
    rename_shop(&t, f.shop, &long).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&format!("/shops/{}/machines", f.shop)).await;

    // Per line: how many lines it takes, and whether it is cut off with "…".
    let lines = "[...document.querySelectorAll('[data-part=header] h1 ~ div p')].map(p => {
        const style = getComputedStyle(p);
        return [Math.round(p.offsetHeight / parseFloat(style.lineHeight)),
                p.scrollWidth > p.clientWidth && style.textOverflow === 'ellipsis'];
    })";
    for (name, path) in setup_pages(f.shop) {
        tab.open(&path).await;
        let cut = name == "Shop";
        assert_eq!(tab.js(lines).await, json!([[1, cut], [1, false]]), "{name}");
        tab.fits(&path, PHONE.0).await;
    }
    chrome.close().await;
}

/// AS1-5: the colour at the top is the page's own, and the words on it are easy to read, in both
/// highlight colours.
#[laravel::test(app = browser_common::create)]
async fn f019_as1_5_each_page_has_its_colour_and_readable_words(app: Application) {
    let Some(chrome) = chrome("f019_as1_5").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let shop = seed(&t).await.shop;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{shop}/machines")).await;

    // The tint, and the lowest contrast with it of the name and of the other words. The tint is
    // strongest at the very top, where the wash is drawn over the card.
    let measure = "(() => {
        const paint = document.createElement('canvas').getContext('2d', { willReadFrequently: true });
        const rgb = (colour, over = [0, 0, 0], alpha = 1) => {
            paint.fillStyle = `rgb(${over})`;
            paint.fillRect(0, 0, 1, 1);
            paint.globalAlpha = alpha;
            paint.fillStyle = colour;
            paint.fillRect(0, 0, 1, 1);
            paint.globalAlpha = 1;
            return [...paint.getImageData(0, 0, 1, 1).data].slice(0, 3);
        };
        const light = c => {
            const [r, g, b] = c.map(v => (v /= 255) <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4);
            return .2126 * r + .7152 * g + .0722 * b;
        };
        const main = document.querySelector('main');
        const tint = main.style.getPropertyValue('--tint');
        const wash = main.querySelector('.bg-linear-to-b');
        const card = rgb(getComputedStyle(main).backgroundColor);
        const behind = light(rgb(tint, card, Number(getComputedStyle(wash).opacity)));
        const contrast = e => {
            const [a, b] = [light(rgb(getComputedStyle(e).color)), behind].sort((x, y) => y - x);
            return (a + .05) / (b + .05);
        };
        const header = main.querySelector('[data-part=header]');
        return { tint: tint.toLowerCase(), name: contrast(header.querySelector('h1')),
                 words: Math.min(...[...header.querySelectorAll('p')].map(contrast)) };
    })()";
    let tints = [
        "#14566b", "#6b4f14", "#4b2a86", "#14604f", "#7a2447", "#38388f", "#853b1e",
    ];
    for accent in ["green", "amber", "sky"] {
        tab.js(format!("document.cookie = 'accent={accent}; Path=/'"))
            .await;
        for ((name, path), tint) in setup_pages(shop).into_iter().zip(tints) {
            tab.open(&path).await;
            let found = tab.js(measure).await;
            assert_eq!(found["tint"], tint, "{name}");
            let readable =
                |part: &str, least: f64| found[part].as_f64().is_some_and(|c| c >= least);
            assert!(
                readable("name", 3.0) && readable("words", 4.5),
                "{name} in {accent}: {found}"
            );
        }
    }
    chrome.close().await;
}

/// AS1-7: a screen reader hears the name and both whole lines, also of one that is cut off, and
/// nothing of the picture.
#[laravel::test(app = browser_common::create)]
async fn f019_as1_7_a_screen_reader_hears_the_words_and_no_picture(app: Application) {
    let Some(chrome) = chrome("f019_as1_7").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let shop = seed(&t).await.shop;
    let long = "Liza's Laundry and Dry Cleaning on the Corner of Main Street";
    rename_shop(&t, shop, long).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&format!("/shops/{shop}/machines")).await;

    for (name, path) in setup_pages(shop) {
        tab.open(&path).await;
        let lines = tab
            .js("[...document.querySelectorAll('[data-part=header] h1 ~ div p')].map(p => p.textContent)")
            .await;
        let lines: Vec<&str> = lines
            .as_array()
            .expect("two lines")
            .iter()
            .filter_map(|line| line.as_str())
            .collect();
        assert_eq!(lines.len(), 2, "{name}: {lines:?}");
        if name == "Shop" {
            assert!(lines[0].starts_with(long), "{lines:?}");
        }
        let tree = tab
            .page
            .execute(GetFullAxTreeParams::default())
            .await
            .expect("the accessibility tree");
        let heard: Vec<(String, String)> = tree
            .result
            .nodes
            .iter()
            .filter(|node| !node.ignored)
            .map(|node| {
                let word = |value: &Option<_>| match value {
                    Some(chromiumoxide::cdp::browser_protocol::accessibility::AxValue {
                        value: Some(value),
                        ..
                    }) => value.as_str().unwrap_or_default().to_owned(),
                    _ => String::new(),
                };
                (word(&node.role), word(&node.name))
            })
            .collect();
        let hears = |role: &str, text: &str| heard.iter().any(|(r, n)| r == role && n == text);
        assert!(hears("heading", name), "{name} is not heard: {heard:?}");
        for line in lines {
            assert!(hears("StaticText", line), "{name}: {line:?} is not heard");
        }
        let pictures: Vec<_> = heard
            .iter()
            .filter(|(role, _)| role == "image" || role == "SvgRoot")
            .collect();
        assert!(pictures.is_empty(), "{name}: {pictures:?}");
    }
    chrome.close().await;
}
