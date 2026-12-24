//! 011 User Story 4 in a real browser: everything the owner could do before the new look is still
//! on its page and still works (`contracts/web-ui.md` "Pages"). Plugs, scans and held records are
//! worked in `browser_forms.rs` and `browser_setup.rs`, zoom and move in `browser_readings.rs`.

mod browser_common;

use app::actions::{Made, void_requests};
use app::models::{CatalogueItem, Phone, Sale, Shift, Shop, User, VoidRequest};

use browser_common::*;
use laravel::testing::prelude::*;

/// The buttons and links of the page's own part, by their words or their label.
const CONTROLS: &str = "[...document.querySelectorAll('main button, main a')]
    .flatMap(e => [e.textContent.trim(), e.getAttribute('aria-label')])";

async fn has(tab: &Tab, path: &str, controls: &[&str], fields: &[&str]) {
    tab.visit(path).await;
    let found = tab.js(CONTROLS).await;
    for word in controls {
        let there = found
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c.as_str().is_some_and(|c| c.starts_with(word)));
        assert!(there, "{path}: no {word:?} in {found}");
    }
    for id in fields {
        let there = tab.js(format!("{} !== null", q(&format!("#{id}")))).await;
        assert_eq!(there, true, "{path}: no #{id}");
    }
}

/// Answers the question a button asked. Headless Chrome delivers no real input once it is up.
async fn confirm(tab: &Tab, label: &str) {
    let yes = button("[role=alertdialog]", label);
    tab.must(format!("{yes} != null"), "no confirm").await;
    tab.js(format!("{yes}.click()")).await;
}

/// Presses `label` in the part of the page that holds `of`.
async fn press_in(tab: &Tab, of: &str, label: &str) {
    let part = format!(
        "[...document.querySelectorAll('main li, main article, main tr, main section')]
            .filter(e => e.textContent.includes({of:?})).findLast(e =>
                [...e.querySelectorAll('button')].some(b => b.textContent.trim() === {label:?}))"
    );
    tab.click(&format!(
        "[...({part})?.querySelectorAll('button') ?? []].find(b => b.textContent.trim() === {label:?})"
    ))
    .await;
}

async fn says(tab: &Tab, text: &str) {
    let there = format!("document.body.innerText.includes({text:?})");
    tab.must(there, &format!("the page does not say {text:?}"))
        .await;
}

struct Records {
    shift: Shift,
    waiting: VoidRequest,
    product: CatalogueItem,
}

/// An attendant's open shift with two sales, one of them asked to be voided, and a product.
async fn records(f: &Fixture) -> Records {
    let shop = Shop::find(f.shop).await.unwrap().expect("the shop");
    let ana = User::factory()
        .attendant(shop.id)
        .state(|u, _| u.username("ana"))
        .create()
        .await
        .unwrap();
    let shift = Shift::factory()
        .recycle(&shop)
        .recycle(&ana)
        .create()
        .await
        .unwrap();
    let sale = || {
        Sale::factory()
            .recycle(&shop)
            .recycle(&shift)
            .recycle(&ana)
            .create()
    };
    let asked = sale().await.unwrap();
    sale().await.unwrap();
    let made = Made::at(app::support::now_ms());
    let waiting = void_requests::request(&ana, &asked, "Wrong item", None, &made)
        .await
        .unwrap();
    let product = CatalogueItem::factory()
        .recycle(&shop)
        .product("sachet")
        .state(|i, _| i.name("Soap"))
        .priced(1_500, ana.id)
        .create()
        .await
        .unwrap();
    Phone::factory()
        .recycle(&shop)
        .state(|p, _| p.name("Old phone".to_owned()))
        .create()
        .await
        .unwrap();
    Records {
        shift,
        waiting,
        product,
    }
}

/// AS4-7: each page still has the controls of everything that could be done on it.
#[laravel::test(app = browser_common::create)]
async fn f011_as4_7_every_page_keeps_its_actions(app: Application) {
    let Some(chrome) = chrome("f011_as4_7").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let r = records(&f).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in("/system").await;
    let shop = |rest: &str| format!("/shops/{}{rest}", f.shop);
    let days = |of: &str| [format!("{of}-from"), format!("{of}-to")];

    let filter = days("filter");
    let filter: Vec<&str> = filter.iter().map(String::as_str).collect();
    let with = |more: &[&'static str]| -> Vec<&str> { [&filter[..], more].concat() };
    let attendant = with(&["filter-attendant"]);
    let events = with(&["filter-machine", "filter-kind", "filter-cause"]);
    has(&tab, &shop("/shifts"), &["Show"], &attendant).await;
    has(
        &tab,
        &format!("/shifts/{}", r.shift.id),
        &["Check against the machines", "Close shift", "Void sale"],
        &["shift-counted"],
    )
    .await;
    has(
        &tab,
        &shop("/void-requests"),
        &["Approve void", "Reject"],
        &[&format!("void-note-{}", r.waiting.id)],
    )
    .await;
    let items = days("items");
    has(
        &tab,
        &shop("/item-sales"),
        &["Show"],
        &[&items[0], &items[1]],
    )
    .await;
    let stock = [
        "stock-from",
        "stock-to",
        "stock-type",
        "stock-item",
        "stock-units",
    ];
    has(&tab, &shop("/stock"), &["Show", "Soap", "Record"], &stock).await;
    has(
        &tab,
        &format!("/items/{}/stock", r.product.id),
        &["Show"],
        &stock[..2],
    )
    .await;
    has(
        &tab,
        &shop("/reconciliations"),
        &["Show", "Washer 1"],
        &attendant,
    )
    .await;
    has(&tab, &shop("/counter"), &["Record sale"], &[]).await;
    has(&tab, &shop("/status"), &["Washer 1"], &[]).await;
    has(&tab, &shop("/events"), &["Show"], &events).await;
    has(
        &tab,
        &shop("/machines"),
        &["Add machine", "Edit Washer 1"],
        &[],
    )
    .await;
    has(
        &tab,
        &shop("/plugs"),
        &["Disable", "Add the plug"],
        &["register-mac", "register-ip", "register-account"],
    )
    .await;
    has(&tab, &shop("/plugs/scan"), &["Back to plugs"], &[]).await;
    has(
        &tab,
        &shop("/accounts"),
        &["Add account", "New password"],
        &[],
    )
    .await;
    has(&tab, &shop("/items"), &["Add item", "Edit", "Retire"], &[]).await;
    has(
        &tab,
        &shop("/attendants"),
        &["Add attendant", "New password", "Disable"],
        &[],
    )
    .await;
    has(&tab, &shop("/phones"), &["Enrol a phone", "Revoke"], &[]).await;
    has(
        &tab,
        &shop("/settings"),
        &["Save"],
        &[
            "settings-name",
            "settings-zone",
            "settings-gap",
            "settings-currency",
        ],
    )
    .await;
    has(&tab, "/shops/new", &[], &["shop-name", "shop-zone"]).await;
    has(&tab, "/system", &["Check the history now"], &[]).await;
    chrome.close().await;
}

/// SC-008, the Sales pages: from Sales alone the owner sells, records stock and takes it back,
/// answers a void, voids a sale and closes the attendant's shift.
#[laravel::test(app = browser_common::create)]
async fn f011_sc008_the_sales_pages_work(app: Application) {
    let Some(chrome) = chrome("f011_sc008_sales").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let r = records(&f).await;
    // The factories stamp the shift with real time, past this clock, which stands still.
    t.clock.advance(60_000);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in("/system").await;
    let go = |label: &str| {
        format!(
            "[...document.querySelectorAll('nav[aria-label=Main] a, nav[aria-label=Sales] a')].find(a => a.textContent.startsWith('{label}'))"
        )
    };

    tab.click(&go("Sales")).await;
    tab.must("location.pathname.endsWith('/shifts')", "not on Shifts")
        .await;
    tab.click(&go("Stock")).await;
    says(&tab, "Soap").await;
    tab.fill("#stock-units", "12").await;
    tab.click(&button("main", "Record")).await;
    let entries = "SELECT count(*) FROM stock_entries";
    assert_eq!(eventually(entries, 1).await, 1, "no stock recorded");
    tab.click(
        "[...document.querySelectorAll('main a')].find(a => a.textContent.trim() === 'Soap')",
    )
    .await;
    tab.click(&button("main", "Reverse")).await;
    tab.fill("main input[id$='-note']", "Counted twice").await;
    tab.click(
        "[...document.querySelectorAll('main button')].findLast(b => b.textContent.trim() === 'Reverse')",
    )
    .await;
    confirm(&tab, "Reverse").await;
    assert_eq!(eventually(entries, 2).await, 2, "not reversed");

    tab.click(&go("Counter")).await;
    tab.click("[...document.querySelectorAll('[aria-label=Items] button')].find(b => b.textContent.includes('Soap'))")
        .await;
    tab.click(&button("form[aria-label=\"New sale\"]", "Record sale"))
        .await;
    let sales = "SELECT count(*) FROM sales";
    assert_eq!(eventually(sales, 3).await, 3, "no sale");

    tab.click(&go("Voids")).await;
    tab.click(&button("main", "Approve void")).await;
    let approved = "SELECT count(*) FROM void_decisions WHERE outcome = 'approve'";
    assert_eq!(eventually(approved, 1).await, 1, "no answer");

    tab.click(&go("Shifts")).await;
    tab.click(&format!(
        "document.querySelector('main a[href=\"/shifts/{}\"]')",
        r.shift.id
    ))
    .await;
    tab.click(&button("main", "Void sale")).await;
    tab.fill("main [id^='void-reason-']", "Rung up twice").await;
    tab.click(
        "[...document.querySelectorAll('main [data-slot=collapsible-content] button')].find(b => b.textContent.trim() === 'Void sale')",
    )
    .await;
    assert_eq!(eventually(approved, 2).await, 2, "not voided");
    tab.fill("#shift-counted", "500").await;
    tab.click(&button("main", "Close shift")).await;
    confirm(&tab, "Close shift").await;
    let open = "SELECT count(*) FROM shifts WHERE closed_ms IS NULL";
    assert_eq!(eventually(open, 0).await, 0, "the shift is still open");
    chrome.close().await;
}

/// SC-008, the Setup and System pages: each add, change, stop and return works.
#[laravel::test(app = browser_common::create)]
async fn f011_sc008_the_setup_pages_work(app: Application) {
    let Some(chrome) = chrome("f011_sc008_setup").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    records(&f).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    let shop = |rest: &str| format!("/shops/{}{rest}", f.shop);
    tab.sign_in(&shop("/machines")).await;

    tab.click(&button("main", "Add machine")).await;
    tab.fill("#machine-name", "Dryer 9").await;
    tab.choose("machine-kind", "Dryer").await;
    tab.click(&button("main", "Add the machine")).await;
    says(&tab, "Dryer 9 added.").await;
    tab.click(&button("main", "Edit Dryer 9")).await;
    let named = "main input[id^='machine-'][id$='-name']";
    tab.fill(named, "Dryer 10").await;
    tab.click(&button("main", "Save")).await;
    let renamed = "SELECT count(*) FROM machines WHERE name = 'Dryer 10'";
    assert_eq!(eventually(renamed, 1).await, 1, "not renamed");

    tab.open(&shop("/items")).await;
    tab.click(&button("main", "Add item")).await;
    tab.fill("#item-name", "Fold").await;
    tab.choose("item-kind", "Service").await;
    tab.fill("#item-price", "40").await;
    tab.click(&button(OVERLAY, "Add the item")).await;
    tab.form_closed().await;
    says(&tab, "Fold").await;
    press_in(&tab, "Fold", "Retire").await;
    confirm(&tab, "Retire").await;
    let retired = "SELECT count(*) FROM catalogue_items WHERE name = 'Fold' AND NOT active";
    assert_eq!(eventually(retired, 1).await, 1, "not retired");
    press_in(&tab, "Fold", "Put back").await;
    assert_eq!(eventually(retired, 0).await, 0, "not put back");

    tab.open(&shop("/attendants")).await;
    tab.click(&button("main", "Add attendant")).await;
    tab.fill("#attendant-username", "ben").await;
    tab.fill("#attendant-password", "test-attendant-1").await;
    tab.fill("#attendant-confirm", "test-attendant-1").await;
    tab.click(&button("main", "Add the attendant")).await;
    let users = "SELECT count(*) FROM users WHERE username = 'ben'";
    assert_eq!(eventually(users, 1).await, 1, "no attendant");
    says(&tab, "ben").await;
    press_in(&tab, "ben", "Disable").await;
    confirm(&tab, "Disable").await;
    let off = "SELECT count(*) FROM users WHERE username = 'ben' AND NOT enabled";
    assert_eq!(eventually(off, 1).await, 1, "not disabled");
    press_in(&tab, "ben", "Enable").await;
    assert_eq!(eventually(off, 0).await, 0, "not enabled");

    tab.open(&shop("/phones")).await;
    press_in(&tab, "Old phone", "Revoke").await;
    confirm(&tab, "Revoke").await;
    let revoked = "SELECT count(*) FROM phones WHERE revoked_ms IS NOT NULL";
    assert_eq!(eventually(revoked, 1).await, 1, "not revoked");

    tab.open(&shop("/settings")).await;
    tab.fill("#settings-name", "Main Street").await;
    tab.click(&button("main", "Save the settings")).await;
    let named = "SELECT count(*) FROM shops WHERE name = 'Main Street'";
    assert_eq!(eventually(named, 1).await, 1, "the shop kept its name");

    tab.open("/shops/new").await;
    tab.fill("#shop-name", "Second").await;
    tab.click("document.querySelector('main form [type=submit]')")
        .await;
    let shops = "SELECT count(*) FROM shops";
    assert_eq!(eventually(shops, 2).await, 2, "no second shop");

    tab.open("/system").await;
    tab.click(&button("main", "Check the history now")).await;
    // The shop's items were stored without history, so what the check says is not the point.
    tab.must(
        "document.querySelector('main [data-verify]') != null",
        "no answer from the check",
    )
    .await;
    chrome.close().await;
}
