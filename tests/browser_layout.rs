//! The owner screens' layout in a real browser (005 SC-006, SC-007; 006 R23): every signed-in
//! page at phone and desktop width with no sideways scroll, 44 px tap targets on a phone, nothing
//! loaded from another host and no CSP violation.

mod browser_common;

use app::models::{PaymentMethodVersion, Shop};
use browser_common::*;
use laravel::testing::prelude::*;

#[laravel::test(app = browser_common::create)]
async fn f005_sc006_every_page_fits_phone_and_desktop_width(app: Application) {
    let Some(chrome) = chrome("f005_sc006_every_page_fits_phone_and_desktop_width").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let pages = owner_pages(&app, &f).await;
    assert!(
        pages.contains(&format!("/shops/{}/status", f.shop)),
        "{pages:?}"
    );

    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in("/system").await;
    for (width, height) in [PHONE, TABLET, DESKTOP] {
        tab.resize(width, height).await;
        for path in &pages {
            tab.visit(path).await;
            tab.fits(path, width).await;
        }
    }
    assert_eq!(tab.csp_violations(), Vec::<String>::new());
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f005_sc006_phone_tap_targets_at_least_44px(app: Application) {
    let Some(chrome) = chrome("f005_sc006_phone_tap_targets_at_least_44px").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;

    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in("/system").await;
    for path in owner_pages(&app, &f).await {
        tab.visit(&path).await;
        let small = tab.small_targets().await;
        assert_eq!(small, json!([]), "{path}: controls under 44 px on a phone");
    }
    chrome.close().await;
}

/// 005 SC-007: with no internet every screen loads and works, so nothing a page loads may come
/// from another host, and the CSP the server sends is never violated.
#[laravel::test(app = browser_common::create)]
async fn f005_sc007_every_screen_loads_from_the_server_alone(app: Application) {
    let Some(chrome) = chrome("f005_sc007_every_screen_loads_from_the_server_alone").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let login = app.get("/login").await;
    let csp = login.header("content-security-policy").unwrap_or_default();
    assert!(
        csp.contains("default-src 'self'"),
        "the test server sends no CSP"
    );

    let tab = chrome.tab(&server, DESKTOP).await;
    tab.open("/login").await;
    assert_eq!(
        tab.foreign_loads().await,
        json!([]),
        "/login loads from another host"
    );
    tab.sign_in("/system").await;
    for path in owner_pages(&app, &f).await {
        tab.visit(&path).await;
        assert_eq!(tab.js("location.pathname").await, path.as_str());
        assert_eq!(
            tab.foreign_loads().await,
            json!([]),
            "{path} loads from another host"
        );
        assert_eq!(
            tab.failed_loads().await,
            json!([]),
            "{path} failed to load a file"
        );
        let filled = "document.querySelector('main').innerText.trim().length > 0";
        assert_eq!(tab.js(filled).await, true, "{path} is empty");
    }
    assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");

    // A form still sends.
    tab.visit(&format!("/shops/{}/machines", f.shop)).await;
    let add = "[...document.querySelectorAll('button')].find(b => b.textContent.trim() === 'Add machine')?.click()";
    tab.js(add).await;
    tab.must(
        "document.getElementById('machine-name') !== null",
        "no machine form",
    )
    .await;
    tab.page
        .find_element("#machine-name")
        .await
        .unwrap()
        .click()
        .await
        .unwrap()
        .type_str("Dryer 1")
        .await
        .unwrap()
        .press_key("Enter")
        .await
        .unwrap();
    tab.must(
        "document.body.textContent.includes('Dryer 1 added.')",
        "a form did not send",
    )
    .await;
    assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");
    chrome.close().await;
}

/// 011 AS4-5: at 360 px the six sections (014 added Queue) are at the bottom, a table is one card per row with each
/// column's name in its cell (its header row is for screen readers alone), a long text has the
/// card's whole width, and nothing on the page is cut off at its side.
#[laravel::test(app = browser_common::create)]
async fn f011_as4_5_a_phone_has_cards_and_the_sections_at_the_bottom(app: Application) {
    let Some(chrome) = chrome("f011_as4_5").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in("/system").await;
    let sections = "(nav => nav.querySelectorAll('a').length === 6
        && Math.round(nav.getBoundingClientRect().bottom) === innerHeight)
        (document.querySelector('nav[aria-label=Main]'))";
    let mut wrong = Vec::new();
    for path in owner_pages(&app, &f).await {
        tab.visit(&path).await;
        tab.fits(&path, PHONE.0).await;
        if tab.js(sections).await != true {
            wrong.push(format!("{path}: the sections are not at the bottom"));
        }
        let found = tab
            .js("(() => { const main = document.querySelector('main');
                  const seen = [...main.querySelectorAll('*')].filter(e => e.checkVisibility());
                  return {
                      tables: seen.filter(e => e.tagName === 'TR' && e.closest('tbody') && !['grid', 'block', 'flex'].includes(getComputedStyle(e).display)).length,
                      squeezed: seen.filter(e => e.tagName === 'TD' && e.textContent.length > 90 && e.clientWidth < e.parentElement.clientWidth * 0.8)
                          .map(e => e.textContent.trim().slice(0, 30)),
                      cut: seen.filter(e => e.closest('svg, thead, [data-slot=scroll-area], [data-scrolls]') === null)
                          .filter(e => { const r = e.getBoundingClientRect(); return r.width > 1 && (r.right > innerWidth + 1 || r.left < -1); })
                          .map(e => e.tagName + ' ' + e.textContent.trim().slice(0, 30)),
                  }; })()")
            .await;
        if found != json!({ "tables": 0, "squeezed": [], "cut": [] }) {
            wrong.push(format!("{path}: {found}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    chrome.close().await;
}

/// 016 FR-030: with every field a shadcn one, From and To still stand side by side in a wide window.
#[laravel::test(app = browser_common::create)]
async fn f016_fr030_the_days_of_a_filter_share_a_line_when_wide(app: Application) {
    let Some(chrome) = chrome("f016_fr030").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in("/system").await;
    for page in ["item-sales", "shifts", "stock", "reconciliations"] {
        tab.visit(&format!("/shops/{}/{page}", f.shop)).await;
        let lines = tab
            .js(
                "new Set([...document.querySelectorAll('main form [data-slot=field]')]
                   .filter(e => /^(From|To)/.test(e.textContent))
                   .map(e => Math.round(e.getBoundingClientRect().top))).size",
            )
            .await;
        assert_eq!(lines, 1, "{page}");
    }
    chrome.close().await;
}

/// 015 AS6-6: the longest number, with no space to break at, is whole and as large as the amount.
#[laravel::test(app = browser_common::create)]
async fn f015_as6_6_the_counter_shows_a_long_number_whole(app: Application) {
    let Some(chrome) = chrome("f015_as6_6").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let (shop, owner) = (t.create_shop("Main").await, t.owner());
    price_list(shop, owner.id, 1).await;
    let shop = Shop::find_or_fail(shop).await.unwrap();
    let number = "1".repeat(30);
    let typed = number.clone();
    PaymentMethodVersion::factory()
        .recycle(&shop)
        .recycle(owner)
        .named("Maya")
        .state(move |v, _| v.number(typed.clone()))
        .create()
        .await
        .unwrap();
    let server = serve(&app).await;
    let page = format!("/shops/{}/counter", shop.id);
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&page).await;

    let figure = |text: &str| {
        format!(
            "[...document.querySelectorAll('[aria-label=\"Pay with Maya\"] p')].find(p => p.textContent.includes('{text}'))"
        )
    };
    for (width, height) in [PHONE, TABLET, DESKTOP] {
        tab.resize(width, height).await;
        tab.visit(&page).await;
        tab.click(&q(
            "form[aria-label=\"New sale\"] [aria-label=Items] button",
        ))
        .await;
        tab.click(&button("form[aria-label=\"New sale\"]", "Maya"))
            .await;
        let shown = figure(&number);
        tab.must(format!("{shown} !== undefined"), "no number to pay to")
            .await;
        let size = |figure: String| format!("getComputedStyle({figure}).fontSize");
        assert_eq!(
            tab.js(size(shown.clone())).await,
            tab.js(size(figure("₱"))).await,
            "at {width}"
        );
        let whole = format!(
            "(p => {{ const [a, b] = [p, p.parentElement].map(e => e.getBoundingClientRect());
                return p.scrollWidth <= p.clientWidth && a.left >= b.left && a.right <= b.right; }})({shown})"
        );
        assert_eq!(tab.js(whole).await, true, "cut at {width}");
        tab.fits(&page, width).await;
    }
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f015_as9_2_the_question_of_deleting_fits(app: Application) {
    let Some(chrome) = chrome("f015_as9_2_layout").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let shop = Shop::find_or_fail(t.create_shop("Main").await)
        .await
        .unwrap();
    let longest = "M".repeat(40);
    PaymentMethodVersion::factory()
        .recycle(&shop)
        .recycle(t.owner())
        .named(&longest)
        .create()
        .await
        .unwrap();
    let page = format!("/shops/{}/payment-methods", shop.id);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&page).await;

    let inside = "(q => [q, ...q.querySelectorAll('*')].every(e => {
        const r = e.getBoundingClientRect();
        return r.left >= 0 && r.right <= innerWidth && r.top >= 0 && r.bottom <= innerHeight;
    }))(document.querySelector('[role=alertdialog]'))";
    for (width, height) in [PHONE, TABLET, DESKTOP] {
        tab.resize(width, height).await;
        tab.visit(&page).await;
        tab.fits(&page, width).await;
        tab.click(&button("main", "Delete")).await;
        tab.asks(&format!("Delete {longest}?")).await;
        tab.still().await;
        tab.must(inside, &format!("the question is cut off at {width}"))
            .await;
        assert_eq!(tab.small_targets().await, json!([]), "at {width}");
        tab.answer("Cancel").await;
    }
    chrome.close().await;
}
