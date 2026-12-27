//! 011 User Story 4 in a real browser: every page is made of the new parts and none keeps an old
//! one, it is dark from the first paint, and the frame around it says what is going on now.

use crate::browser_common;

use app::models::{Machine, Shift, Shop, User};
use app::services::DriverError;
use app::support::fake::Behaviour;
use browser_common::*;
use chromiumoxide::cdp::browser_protocol::emulation::{MediaFeature, SetEmulatedMediaParams};
use laravel::testing::prelude::*;

/// The word above the title and the colour behind it, for the page at `path`.
fn header_of(path: &str) -> (&'static str, &'static str) {
    let ends = |end: &str| path.ends_with(end);
    match path {
        _ if path.contains("/counter/") => ("Sales", "#4B2A86"),
        _ if path.contains("/reconciliation") => ("Sales", "#14566B"),
        _ if path.contains("/shifts") => ("Sales", "#4B2A86"),
        _ if ends("/voids") => ("Sales", "#6B4A08"),
        _ if ends("/held") => ("Sales", "#7D2013"),
        _ if ends("/items") => ("Sales", "#7A1B4C"),
        _ if path.contains("/stock") => ("Sales", "#1F5A2A"),
        _ if ends("/sales") => ("Sales", "#4B2A86"),
        _ if ends("/counter") => ("Sales", "#27479C"),
        _ if ends("/queue") => ("The shop", "#3D2F7A"),
        _ if ends("/released") || ends("/unpaid") || path.starts_with("/orders/") => {
            ("Queue", "#3D2F7A")
        }
        _ if ends("/status") => ("Status", "#27479C"),
        _ if ends("/readings") => ("Washer", "#0B2C70"),
        _ if ends("/events") => ("Events", "#7D2013"),
        _ if ends("/machines") => ("Setup", "#14566b"),
        _ if ends("/meters") => ("Setup", "#6b4f14"),
        _ if ends("/prices") => ("Setup", "#4B2A86"),
        _ if ends("/queues") => ("Setup", "#5a3a14"),
        _ if path.contains("/payments/taken") => ("Sales", "#4A5A10"),
        _ if ends("/payments") => ("Setup", "#14604f"),
        _ if ends("/attendants") => ("Setup", "#7a2447"),
        _ if ends("/devices") => ("Setup", "#38388f"),
        _ if ends("/settings") => ("Setup", "#853b1e"),
        _ if ends("/system") => ("System", "#0D5A4D"),
        _ => ("Setup", "#333333"),
    }
}

/// AS4-1: the one title of every page is in the new header, on its section's colour, and no box of the
/// old look is left.
#[laravel::test(app = browser_common::create)]
async fn f011_as4_1_every_page_has_the_new_look(app: Application) {
    let Some(chrome) = chrome("f011_as4_1").await else {
        return;
    };
    let mut t = Api::new(&app).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    let signed_out = "document.querySelectorAll('main h1').length === 1
        && document.querySelector('[data-part=pictures]') !== null";
    tab.open("/setup").await;
    assert_eq!(tab.js(signed_out).await, true, "/setup keeps its old look");
    t.set_up_owner().await;
    tab.open("/login").await;
    assert_eq!(tab.js(signed_out).await, true, "/login keeps its old look");

    let f = seed(&t).await;
    tab.sign_in("/no-such-page").await;
    assert_eq!(tab.js(signed_out).await, true, "the error page is old");

    let mut wrong = Vec::new();
    for path in owner_pages(&app, &f).await {
        tab.open(&path).await;
        let (word, tint) = header_of(&path);
        let found = tab
            .js("(() => { const main = document.querySelector('main');
                  const titles = [...main.querySelectorAll('h1')];
                  const header = main.querySelector('header[data-part=header]');
                  return {
                      titles: titles.length,
                      word: titles[0] && header?.contains(titles[0]) ? header.querySelector('p').textContent : null,
                      tint: main.style.getPropertyValue('--tint'),
                      old: [...main.querySelectorAll('[data-slot=card]')]
                          .map(e => e.tagName + ' ' + (e.dataset.slot ?? '')),
                  }; })()")
            .await;
        let right = json!({ "titles": 1, "word": word, "tint": tint, "old": [] });
        if found != right {
            wrong.push(format!("{path}: {found}, not {right}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    chrome.close().await;
}

/// AS4-2: a device set to light mode gets the same dark page, and nothing is painted before the
/// style that makes it dark is there.
#[laravel::test(app = browser_common::create)]
async fn f011_as4_2_dark_from_the_first_paint_on_a_light_device(app: Application) {
    let Some(chrome) = chrome("f011_as4_2").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    let light = SetEmulatedMediaParams::builder()
        .feature(MediaFeature::new("prefers-color-scheme", "light"))
        .build();
    tab.page.execute(light).await.expect("a light device");

    let dark = "(() => {
        const paint = performance.getEntriesByName('first-paint')[0]?.startTime ?? Infinity;
        const styles = [...document.querySelectorAll('head link[rel=stylesheet]')].map(l => l.href);
        const loaded = performance.getEntriesByType('resource')
            .filter(e => styles.includes(e.name)).map(e => e.responseEnd);
        return matchMedia('(prefers-color-scheme: light)').matches
            && getComputedStyle(document.body).backgroundColor === 'rgb(0, 0, 0)'
            && getComputedStyle(document.documentElement).colorScheme === 'dark'
            && document.querySelector('head meta[name=color-scheme]')?.content === 'dark'
            && loaded.length > 0 && loaded.every(end => end <= paint);
    })()";
    tab.open("/login").await;
    tab.must(dark, "the sign-in page is not dark").await;
    tab.sign_in(&format!("/shops/{}/status", f.shop)).await;
    tab.must(dark, "Status is not dark").await;
    chrome.close().await;
}

/// AS4-4: the bar says whose shift is open, with its cash, and which machines run; each opens its
/// page, and past three the rest are behind one link.
#[laravel::test(app = browser_common::create)]
async fn f011_as4_4_the_bar_says_what_is_going_on(app: Application) {
    let Some(chrome) = chrome("f011_as4_4").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    let machines = running_machines(&t, shop, 5).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    let bar = "document.querySelector('aside[aria-label=Now]')";
    let link = |text: &str| {
        format!("[...{bar}.querySelectorAll('a')].find(a => a.textContent.includes('{text}'))")
    };

    tab.sign_in(&format!("/shops/{shop}/events")).await;
    tab.must(
        format!("{bar}.innerText.includes('No shift open')"),
        "it does not say that no shift is open",
    )
    .await;
    tab.must(
        format!("{bar}.querySelectorAll('a[href$=\"/readings\"]').length === 3"),
        "not three running machines",
    )
    .await;
    tab.click(&link("+2 more")).await;
    tab.must("location.pathname.endsWith('/status')", "not on Status")
        .await;
    tab.click(&link("Washer 1")).await;
    let page = format!("/shops/{shop}/machines/{}/readings", machines[0]);
    tab.must(
        format!("location.pathname === '{page}'"),
        "the machine did not open",
    )
    .await;

    let main = Shop::find(shop).await.unwrap().expect("the shop");
    let jun = User::factory()
        .attendant(shop)
        .state(|u, _| u.username("jun"))
        .create()
        .await
        .unwrap();
    let shift = Shift::factory()
        .recycle(&main)
        .recycle(&jun)
        .create()
        .await
        .unwrap();
    tab.open(&format!("/shops/{shop}/events")).await;
    let says = tab.js(format!("{bar}.innerText")).await;
    let says = says.as_str().unwrap();
    for part in ["jun's shift", "Open since", "Expected cash", "₱"] {
        assert!(says.contains(part), "no {part:?} in {says:?}");
    }
    tab.click(&link("jun's shift").replace("jun's", "jun\\'s"))
        .await;
    tab.must(
        format!("location.pathname === '/shifts/{}'", shift.id),
        "the shift did not open",
    )
    .await;
    chrome.close().await;
}

/// AS4-6: on a tablet the side panel is pictures only, and every section and machine in it still
/// has its name for a screen reader.
#[laravel::test(app = browser_common::create)]
async fn f011_as4_6_a_tablet_has_pictures_with_names(app: Application) {
    let Some(chrome) = chrome("f011_as4_6").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, (1000, 800)).await;
    tab.sign_in(&format!("/shops/{}/events", f.shop)).await;
    let names = "[...document.querySelectorAll('aside nav[aria-label=Main] a')]
        .map(a => (a.getAttribute('aria-label') ?? a.textContent).trim())";
    assert_eq!(
        tab.js(names).await,
        json!(["Sales", "Queue", "Status", "Events", "Setup", "System"])
    );
    let drawn = "[...document.querySelectorAll('aside nav[aria-label=Main] a, aside nav[aria-label=\"Your machines\"] a')]
        .every(a => a.querySelector('svg, [data-moves], [data-picture]') !== null && a.getBoundingClientRect().width <= 76)";
    assert_eq!(tab.js(drawn).await, true, "not pictures only");
    let machine = "document.querySelector('nav[aria-label=\"Your machines\"] a').innerText";
    assert!(
        tab.js(machine)
            .await
            .as_str()
            .is_some_and(|n| n.contains("Washer 1")),
        "the machine has no name"
    );
    chrome.close().await;
}

/// AS4-8: on every width a washer and a dryer at work stand whole beside the sign-in form, nothing
/// else moves, and with reduced motion they stand still.
#[laravel::test(app = browser_common::create)]
async fn f011_as4_8_a_washer_and_a_dryer_are_at_work_beside_sign_in(app: Application) {
    let Some(chrome) = chrome("f011_as4_8").await else {
        return;
    };
    let _t = Api::with_owner(&app).await;
    let server = serve(&app).await;
    let whole = "(() => {
        const wall = document.querySelector('[data-part=pictures]').getBoundingClientRect();
        const machines = [...document.querySelectorAll('[data-part=pictures] :is([data-picture=washer], [data-picture=dryer])')];
        return machines.length === 2 && machines.every(m => {
            const box = m.getBoundingClientRect();
            return box.width >= 80 && box.left >= wall.left && box.right <= wall.right
                && box.top >= wall.top && box.bottom <= wall.bottom;
        }) && document.documentElement.scrollWidth <= innerWidth;
    })()";
    let moving = "(() => {
        const running = document.getAnimations().filter(a => a.playState === 'running');
        const machines = [...document.querySelectorAll('[data-part=pictures] :is([data-picture=washer], [data-picture=dryer])')];
        return [running.length > 0, running.every(a => machines.some(m => m.contains(a.effect.target)))];
    })()";
    // Beside the wall in its own column, and under it in the middle.
    let form = "(() => {
        const form = document.querySelector('form').getBoundingClientRect();
        const under = innerWidth <= 820;
        return form.width <= 440 && (!under || Math.abs(form.left + form.right - document.body.clientWidth) <= 2);
    })()";
    for size in [DESKTOP, (1920, 1080), (1000, 800), (768, 1024), (360, 740)] {
        let tab = chrome.tab(&server, size).await;
        tab.open("/login").await;
        assert_eq!(tab.js(form).await, true, "the form at {size:?}");
        assert_eq!(tab.js(whole).await, true, "cut off at {size:?}");
        assert_eq!(tab.js(moving).await, json!([true, true]), "at {size:?}");
        let reduce = SetEmulatedMediaParams::builder()
            .feature(MediaFeature::new("prefers-reduced-motion", "reduce"))
            .build();
        tab.page.execute(reduce).await.expect("reduced motion");
        assert_eq!(tab.js(moving).await, json!([false, true]), "at {size:?}");
        assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");
    }
    chrome.close().await;
}

/// AS5-4: in every highlight a good result, a warning and a problem have the same three colours, and
/// each comes with words. The last one picked in the menu is still there after logging out.
#[laravel::test(app = browser_common::create)]
async fn f011_as5_4_the_highlight_leaves_good_warning_and_problem_alone(app: Application) {
    let Some(chrome) = chrome("f011_as5_4").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    let status = format!("/shops/{}/status", f.shop);
    tab.sign_in(&status).await;

    // A problem (the meter stops answering) and a warning (a machine with no meter) on Status.
    let shop = Shop::find(f.shop).await.unwrap().expect("the shop");
    Machine::factory().recycle(&shop).create().await.unwrap();
    f.meter
        .set(|p| p.behaviour = Behaviour::Fail(DriverError::Unreachable("unplugged".into())));
    let gap = "document.querySelector('[data-status=offline]') !== null";
    let within = std::time::Duration::from_secs(THRESHOLD_S + 3);
    assert!(tab.wait_for(gap, within).await.is_some(), "no gap shown");

    // What each part with a meaning is painted in, and those no words explain.
    let meanings = "['good', 'warning', 'destructive'].flatMap(name =>
        [...document.querySelectorAll(`.text-${name}, .text-${name}-foreground`)]
            .filter(e => e.checkVisibility())
            .map(e => {
                const near = e.closest('p, li, td, tr, a, button, article, section') ?? e;
                const words = /[a-z]{2,}/i.test(e.textContent) || /[a-z]{2,}/i.test(near.textContent);
                return `${name} ${getComputedStyle(e).color} ${words ? 'with words' : 'ALONE'}`;
            }))";
    let pages = owner_pages(&app, &f).await;
    let mut seen = Vec::new();
    for (accent, colour) in [
        ("Green", "rgb(74, 222, 128)"),
        ("Sky", "rgb(56, 205, 247)"),
        ("Amber", "rgb(255, 194, 71)"),
    ] {
        if accent != "Green" {
            tab.click(&button("body", &format!("Account: {OWNER_USERNAME}")))
                .await;
            let choice = format!(
                "[...document.querySelectorAll('[role=menuitemradio]')].find(e => e.textContent.trim() === '{accent}')"
            );
            tab.click(&choice).await;
            tab.must(
                format!("{HIGHLIGHT} === {colour:?}"),
                "the choice does not show at once",
            )
            .await;
        }
        let mut found = std::collections::BTreeSet::new();
        for path in &pages {
            tab.open(path).await;
            assert_eq!(tab.js(HIGHLIGHT).await, colour, "{path} in {accent}");
            let here = tab.js(meanings).await;
            let here = here.as_array().expect("a list").iter();
            found.extend(here.map(|m| m.as_str().unwrap_or_default().to_owned()));
        }
        seen.push(found);
    }
    let want = [
        "destructive rgb(255, 128, 128) with words",
        "good rgb(74, 222, 128) with words",
        "warning rgb(255, 194, 71) with words",
    ];
    assert_eq!(seen[0].iter().collect::<Vec<_>>(), want, "in green");
    assert_eq!(seen[1], seen[0], "in sky");
    assert_eq!(seen[2], seen[0], "in amber");

    tab.open(&status).await;
    tab.click(&button("body", &format!("Account: {OWNER_USERNAME}")))
        .await;
    let log_out = "[...document.querySelectorAll('[role=menuitem]')].find(e => e.textContent.trim() === 'Log out')";
    tab.click(log_out).await;
    tab.must("location.pathname === '/login'", "not logged out")
        .await;
    tab.open("/login").await;
    assert_eq!(tab.js(HIGHLIGHT).await, "rgb(255, 194, 71)", "sign-in page");
    chrome.close().await;
}
