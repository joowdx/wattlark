//! Accessibility of the owner screens in a real browser (005 FR-019, 006 R23): no serious or
//! critical axe finding on any page at phone and desktop width, and live changes announced.

mod browser_common;
mod f014_common;

use app::models::{PaymentMethodVersion, Shop};
use app::services::DriverError;
use app::support::fake::Behaviour;
use browser_common::*;
use f014_common::{Floor, answered, because, dry, floor, on, put_in, step, wash};
use laravel::testing::prelude::*;

#[laravel::test(app = browser_common::create)]
async fn f006_signed_out_pages_phone_and_desktop(app: Application) {
    let Some(chrome) = chrome("f006_signed_out_pages_phone_and_desktop").await else {
        return;
    };
    let axe = axe_source();
    let mut t = Api::new(&app).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;

    for (width, height) in [PHONE, DESKTOP] {
        tab.resize(width, height).await;
        tab.open("/setup").await;
        assert_eq!(tab.js("location.pathname").await, "/setup");
        tab.fits("/setup", width).await;
        tab.axe_clean("/setup", &axe).await;
    }

    t.set_up_owner().await;
    for (width, height) in [PHONE, DESKTOP] {
        tab.resize(width, height).await;
        tab.open("/login").await;
        tab.fits("/login", width).await;
        tab.axe_clean("/login", &axe).await;

        // With the generic refusal shown, too.
        tab.js(format!(
            "(() => {{ document.getElementById('login-username').value = {OWNER_USERNAME:?};
              const pw = document.getElementById('login-password');
              pw.value = 'not-the-password'; pw.form.requestSubmit(); }})()"
        ))
        .await;
        tab.must(
            "document.querySelector('[role=alert]') !== null",
            "no refusal shown",
        )
        .await;
        tab.fits("/login", width).await;
        tab.axe_clean("/login", &axe).await;
    }
    assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f006_every_page_phone_and_desktop(app: Application) {
    let Some(chrome) = chrome("f006_every_page_phone_and_desktop").await else {
        return;
    };
    let axe = axe_source();
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in("/system").await;

    let pages = owner_pages(&app, &f).await;
    for (width, height) in [PHONE, DESKTOP] {
        tab.resize(width, height).await;
        for path in &pages {
            let path = path.as_str();
            tab.visit(path).await;
            tab.fits(path, width).await;
            tab.axe_clean(path, &axe).await;
        }
    }
    assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f011_sc007_every_page_at_three_widths(app: Application) {
    every_page_in(app, "green").await;
}

#[laravel::test(app = browser_common::create)]
async fn f011_sc007_every_page_at_three_widths_in_amber(app: Application) {
    every_page_in(app, "amber").await;
}

/// 011 SC-007: on every page at each width no serious axe finding, every control is at least 44 px
/// tall and no word is under 14 px, in either highlight.
async fn every_page_in(app: Application, accent: &str) {
    let Some(chrome) = chrome(&format!("f011_sc007_{accent}")).await else {
        return;
    };
    let axe = axe_source();
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in("/system").await;
    tab.js(format!("document.cookie = 'accent={accent}; Path=/'"))
        .await;

    let small_words = "[...document.querySelectorAll('body *')]
        .filter(e => [...e.childNodes].some(n => n.nodeType === 3 && n.textContent.trim() !== ''))
        .filter(e => e.checkVisibility() && !e.closest('svg, script, style') && parseFloat(getComputedStyle(e).fontSize) < 14)
        .map(e => e.textContent.trim().slice(0, 30))";
    let pages = owner_pages(&app, &f).await;
    let mut wrong = Vec::new();
    for (width, height) in [PHONE, TABLET, DESKTOP] {
        tab.resize(width, height).await;
        for path in &pages {
            tab.visit(path).await;
            let shown = tab.js("document.documentElement.dataset.accent").await;
            assert_eq!(shown, accent, "{path}");
            tab.fits(path, width).await;
            tab.axe_clean(path, &axe).await;
            for (what, found) in [
                ("controls under 44 px", tab.small_targets().await),
                ("words under 14 px", tab.js(small_words).await),
            ] {
                if found != json!([]) {
                    wrong.push(format!("{path} at {width}: {what}: {found}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    chrome.close().await;
}

/// 016 SC-006, FR-018: every form at each width, as it opens, has no serious axe finding, no control
/// under 44 px and nothing past the side of the window.
#[laravel::test(app = browser_common::create)]
async fn f016_sc006_every_form_at_three_widths(app: Application) {
    let Some(chrome) = chrome("f016_sc006").await else {
        return;
    };
    let axe = axe_source();
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let items = price_list(f.shop, t.owner().id, 3).await;
    let forms = owner_forms(&f).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in("/system").await;

    let list = format!("/shops/{}/items", f.shop);
    let mut wrong = Vec::new();
    for (width, height) in [PHONE, (768, 1024), DESKTOP] {
        tab.resize(width, height).await;
        let edit = if width < 821 {
            menu_item("Edit")
        } else {
            item_button(&items[2], "Edit")
        };
        let price_list = [
            (&list, button("main", "Add item"), "Add item"),
            (&list, edit, "Edit Item 03"),
        ];
        let others = forms
            .iter()
            .map(|form| (&form.path, form.opener.clone(), form.title.as_str()));
        for (path, opener, title) in price_list.into_iter().chain(others) {
            tab.visit(path).await;
            if opener.contains("menuitem") {
                tab.click(&item_menu(&items[2])).await;
            }
            tab.open_form(&opener, title).await;
            tab.still().await;
            tab.fits(title, width).await;
            tab.axe_clean(title, &axe).await;
            let small = tab.small_targets().await;
            if small != json!([]) {
                wrong.push(format!("{title} at {width}: controls under 44 px: {small}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    chrome.close().await;
}

/// 015 AS6-5: the form that adds a method by its number, with both fields refused, and the list with
/// the longest number there is.
#[laravel::test(app = browser_common::create)]
async fn f015_as6_5_a_refused_number_at_three_widths(app: Application) {
    let Some(chrome) = chrome("f015_as6_5").await else {
        return;
    };
    let axe = axe_source();
    let shop = Api::with_owner(&app).await.create_shop("Main").await;
    let page = format!("/shops/{shop}/payment-methods");
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&page).await;

    for (width, height) in [PHONE, TABLET, DESKTOP] {
        tab.resize(width, height).await;
        tab.visit(&page).await;
        let add = button("main", "Name and number");
        tab.open_form(&add, "Add payment method").await;
        // The browser's own check would stop the empty form before the server sees it.
        tab.js("document.getElementById('method-name').form.noValidate = true")
            .await;
        tab.click(&button(OVERLAY, "Add")).await;
        for field in ["name", "number"] {
            let error = format!("#method-{field}-error");
            tab.must(format!("{} !== null", q(&error)), "a field has no error")
                .await;
        }
        tab.still().await;
        tab.fits(&page, width).await;
        tab.axe_clean(&page, &axe).await;
        assert_eq!(tab.small_targets().await, json!([]), "at {width}");
    }

    tab.fill("#method-name", "Maya").await;
    tab.fill("#method-number", &"1".repeat(30)).await;
    tab.click(&button(OVERLAY, "Add")).await;
    tab.form_closed().await;
    for (width, height) in [PHONE, TABLET, DESKTOP] {
        tab.resize(width, height).await;
        tab.visit(&page).await;
        tab.must(
            format!("document.body.textContent.includes('{}')", "1".repeat(30)),
            "the number is not in the list",
        )
        .await;
        tab.fits(&page, width).await;
        tab.axe_clean(&page, &axe).await;
    }
    chrome.close().await;
}

/// 015 AS9-2: the question before a method is deleted.
#[laravel::test(app = browser_common::create)]
async fn f015_as9_2_the_question_of_deleting_reads_well(app: Application) {
    let Some(chrome) = chrome("f015_as9_2_a11y").await else {
        return;
    };
    let axe = axe_source();
    let t = Api::with_owner(&app).await;
    let shop = Shop::find_or_fail(t.create_shop("Main").await)
        .await
        .unwrap();
    PaymentMethodVersion::factory()
        .recycle(&shop)
        .recycle(t.owner())
        .named("Card")
        .create()
        .await
        .unwrap();
    let page = format!("/shops/{}/payment-methods", shop.id);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&page).await;

    for (width, height) in [PHONE, TABLET, DESKTOP] {
        tab.resize(width, height).await;
        tab.visit(&page).await;
        tab.click(&button("main", "Delete")).await;
        tab.asks("Delete Card?").await;
        tab.still().await;
        tab.axe_clean(&page, &axe).await;
        tab.answer("Cancel").await;
    }
    chrome.close().await;
}

/// FR-019: a machine's state changes and the disconnected banner are announced.
#[laravel::test(app = browser_common::create)]
async fn f005_fr019_live_regions(app: Application) {
    let Some(chrome) = chrome("f005_fr019_live_regions").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let _clock = pump(&t.clock);
    let mut server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&format!("/shops/{}/status", f.shop)).await;

    let announced =
        "(el => el !== null && el.closest('[aria-live], [role=status], [role=alert]') !== null)";
    let state = format!(
        "document.querySelector('#device-{} [data-status]')",
        f.device
    );
    tab.must(format!("{state}?.textContent === 'Idle'"), "not idle")
        .await;
    assert_eq!(tab.js(format!("{announced}({state})")).await, true);

    f.plug
        .set(|p| p.behaviour = Behaviour::Fail(DriverError::Unreachable("gone".into())));
    let gap = format!("{state}?.textContent === 'Offline'");
    let within = std::time::Duration::from_secs(THRESHOLD_S + 3);
    assert!(tab.wait_for(&gap, within).await.is_some(), "gap not shown");
    assert_eq!(tab.js(format!("{announced}({state})")).await, true);

    server.cut();
    let banner = "[...document.querySelectorAll('[role=status]')].find(e => e.textContent.includes('Disconnected')) ?? null";
    tab.must(format!("({banner}) !== null"), "no disconnected banner")
        .await;
    assert_eq!(tab.js(format!("{announced}({banner})")).await, true);
    server.resume().await;
    chrome.close().await;
}

/// An order in each stage, and one of two loads. The dry of the one that is ready was not done.
async fn an_order_in_every_stage(f: &Floor<'_>) {
    let washing = f.sell(1, 0, None).await;
    f.marked(&washing, &[put_in(wash(1), &f.washer2)]).await;
    let two_loads = f.sell(2, 2, Some("Mrs. Reyes")).await;
    f.marked(&two_loads, &[put_in(wash(1), &f.p.washer)]).await;
    let to_dry = f.sell(1, 1, Some("Ana")).await;
    let shared = answered(put_in(wash(1), &f.washer2), "together");
    f.marked(&to_dry, std::slice::from_ref(&shared)).await;
    f.marked(&to_dry, &[on("take_out", wash(1))]).await;
    let drying = f.sell(0, 1, Some("Ben")).await;
    f.marked(&drying, &[put_in(dry(1), &f.p.dryer)]).await;
    let to_fold = f.sell(1, 0, None).await;
    f.marked(&to_fold, &[shared]).await;
    f.marked(&to_fold, &[on("take_out", wash(1))]).await;
    let ready = f
        .sell(0, 1, Some("A name of forty letters, the longest one"))
        .await;
    let not_dried = because(on("not_done", dry(1)), "Taken home wet");
    f.marked(&ready, &[not_dried, step("packed")]).await;
}

/// 014 FR-029: the queue and what a tap on an order opens, at each width: no serious axe finding,
/// nothing past the side, every control at least 44 px tall.
#[laravel::test(app = browser_common::create)]
async fn f014_fr029_the_queue_at_three_widths(app: Application) {
    let Some(chrome) = chrome("f014_fr029_widths").await else {
        return;
    };
    let axe = axe_source();
    let f = floor(&app).await;
    an_order_in_every_stage(&f).await;
    let gone = f.sell(1, 1, Some("Mrs. Reyes")).await;
    f.marked(&gone, &[because(step("released"), "Taken home wet")])
        .await;
    let owed = f.sell_later(None, 0, 1).await;
    let not_dried = because(on("not_done", dry(1)), "Taken home wet");
    f.marked(&owed, &[not_dried, step("packed")]).await;
    let queue = f.p.path("/queue");
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in_as_factory_owner(&queue).await;

    let sheet = "[role=dialog]";
    let row = |number: i64| q(&format!("[data-order=\"{number}\"]"));
    for (width, height) in [PHONE, TABLET, DESKTOP] {
        tab.resize(width, height).await;
        tab.open(&queue).await;
        let clean = async |what: &str| {
            tab.still().await;
            tab.fits(what, width).await;
            tab.axe_clean(what, &axe).await;
            assert_eq!(tab.small_targets().await, json!([]), "{what} at {width}");
        };
        clean("the queue").await;

        tab.open_form(&row(2), "Order 2").await;
        clean("an order of two loads").await;
        tab.click(&button(sheet, "Not done, load 2")).await;
        clean("why a load is not washed").await;
        tab.open(&queue).await;
        tab.open_form(&row(3), "Order 3").await;
        tab.click(&button(sheet, "Put in a dryer")).await;
        clean("the dryers").await;
        tab.click(&q(&format!("{sheet} [data-machine=\"Dryer 1\"]")))
            .await;
        clean("whose clothes are in the dryer").await;
        tab.open(&queue).await;
        tab.open_form(&row(3), "Order 3").await;
        tab.click(&button(sheet, "Packed")).await;
        clean("a load nobody marked").await;
        tab.open(&queue).await;
        tab.open_form(&row(3), "Order 3").await;
        tab.click(&button(sheet, "Release now")).await;
        clean("why an order leaves before it is ready").await;
        tab.open(&queue).await;
        tab.fill("#search", &gone.number.to_string()).await;
        tab.open_form(&row(gone.number), &format!("Order {}", gone.number))
            .await;
        clean("a released order").await;
        tab.click(&button(sheet, "Not released")).await;
        clean("why an order is not released").await;
        for (choice, what) in [
            ("Take payment", "how an order is paid"),
            ("Release without payment", "why an order leaves unpaid"),
        ] {
            tab.open(&queue).await;
            tab.open_form(&row(owed.number), &format!("Order {}", owed.number))
                .await;
            tab.click(&button(sheet, choice)).await;
            clean(what).await;
        }
    }
    assert_eq!(tab.csp_violations(), Vec::<String>::new());
    chrome.close().await;
}

/// 014 FR-029: seen without colour, the sign of each stage differs from every other.
#[laravel::test(app = browser_common::create)]
async fn f014_fr029_the_stages_are_told_apart_without_colour(app: Application) {
    let Some(chrome) = chrome("f014_fr029_grey").await else {
        return;
    };
    let f = floor(&app).await;
    an_order_in_every_stage(&f).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in_as_factory_owner(&f.p.path("/queue")).await;

    let mut signs = Vec::new();
    for stage in ["to_wash", "washing", "to_dry", "drying", "to_fold", "ready"] {
        signs.push((stage, tab.grey(&q(&format!("[data-sign={stage}]"))).await));
    }
    for (i, (stage, sign)) in signs.iter().enumerate() {
        let lines = sign.pixels().filter(|p| p.0[0] > 200).count();
        assert!(lines > 50, "{stage} has no drawing to see");
        for (other, drawing) in &signs[i + 1..] {
            let differ = sign
                .pixels()
                .zip(drawing.pixels())
                .filter(|(a, b)| (a.0[0] > 128) != (b.0[0] > 128))
                .count();
            assert!(differ > 100, "{stage} and {other} differ in {differ} dots");
        }
    }
    chrome.close().await;
}
