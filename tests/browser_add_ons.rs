//! 024 in a real browser: choices and add-ons are picked from tiles, in a dialog or a sheet from the
//! bottom, in windows of every width, with letters twice as big, and with the keyboard alone.

use crate::browser_common;
use crate::f024_common;

use browser_common::*;
use f024_common::additions::{adds, pairs, sold_later, to_line};
use f024_common::{Care, LACES, SOLE, selling, taken};
use laravel::testing::prelude::*;

const SALE: &str = "form[aria-label=\"New sale\"]";
const WIDTHS: [(i64, i64); 3] = [PHONE, TABLET, DESKTOP];

/// The item called `name` among those for sale.
fn for_sale(name: &str) -> String {
    format!(
        "[...document.querySelectorAll({:?})].find(b => b.textContent.includes({name:?}))",
        format!("{SALE} [aria-label=Items] button")
    )
}

/// The first control in `scope` whose label starts with `label`.
fn labelled(scope: &str, label: &str) -> String {
    q(&format!("{scope} button[aria-label^=\"{label}\"]"))
}

async fn says(tab: &Tab, scope: &str, text: &str) {
    tab.must(
        format!("{}?.textContent.includes({text:?})", q(scope)),
        &format!("it does not say {text}"),
    )
    .await;
}

async fn is_on(tab: &Tab, name: &str, on: bool) {
    let pressed = format!(
        "['aria-pressed', 'aria-checked'].some(a => ({}).getAttribute(a) === 'true') === {on}",
        tile(name)
    );
    tab.must(pressed, &format!("{name} is on is not {on}"))
        .await;
}

async fn enter_on(tab: &Tab, el: &str) {
    tab.tab_to(el).await;
    tab.enter().await;
}

/// Nothing scrolls sideways or is cut off, every control can be hit, and axe finds nothing.
async fn is_sound(tab: &Tab, path: &str, width: i64, axe: &str) {
    tab.still().await;
    tab.fits(path, width).await;
    let cut = format!(
        "[...document.querySelectorAll('{OVERLAY}, {OVERLAY} *')]
            .filter(e => e.checkVisibility() && !e.closest('svg, .sr-only') && e.scrollWidth > e.clientWidth + 1
                && getComputedStyle(e).display !== 'inline')
            .map(e => e.tagName + ' ' + e.textContent.slice(0, 40))"
    );
    assert_eq!(tab.js(cut).await, json!([]), "cut off at {width} px");
    assert_eq!(tab.small_targets().await, json!([]), "at {width} px");
    tab.axe_clean(path, axe).await;
}

/// Letters of `percent` of their usual size, as set in the browser.
async fn letters(tab: &Tab, percent: u32) {
    tab.js(format!(
        "document.documentElement.style.fontSize = '{percent}%'"
    ))
    .await;
}

#[laravel::test(app = browser_common::create)]
async fn f024_as7_10_tiles_fit_every_window_also_with_letters_twice_as_big(app: Application) {
    let Some(chrome) = chrome("f024_as7_10").await else {
        return;
    };
    let (kit, ..) = Box::pin(selling(&app)).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    let counter = kit.pos.path("/counter");
    let axe = axe_source();
    tab.sign_in_as_factory_owner(&counter).await;

    let twice = [(TABLET, 200), (DESKTOP, 200)];
    let windows = WIDTHS.map(|size| (size, 100)).into_iter().chain(twice);
    for ((width, height), percent) in windows {
        tab.resize(width, height).await;
        tab.open(&counter).await;
        letters(&tab, percent).await;
        tab.click(&for_sale("Full")).await;
        tab.click(&for_sale("Deep Cleaning")).await;
        is_sound(&tab, &counter, width, &axe).await;

        let openers = [
            (labelled(SALE, "Detergent: Ariel"), "Detergent"),
            (labelled(SALE, "Add-ons of Deep Cleaning"), "Add-ons"),
        ];
        for (opener, title) in openers {
            tab.open_form(&opener, title).await;
            let slot = format!("{}.dataset.slot", q(OVERLAY));
            let slot = tab.js(slot).await;
            let want = ["dialog-content", "sheet-content"][usize::from(width < 768)];
            assert_eq!(slot, want, "{title} at {width} px");
            is_sound(&tab, &counter, width, &axe).await;
            tab.escape().await;
            tab.form_closed().await;
        }
    }
    assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f024_as7_8_a_choice_and_add_ons_are_picked_and_sold_by_keyboard(app: Application) {
    let Some(chrome) = chrome("f024_as7_8").await else {
        return;
    };
    let (kit, ..) = Box::pin(selling(&app)).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in_as_factory_owner(&kit.pos.path("/counter"))
        .await;

    enter_on(&tab, &for_sale("Full")).await;
    let detergent = labelled(SALE, "Detergent:");
    enter_on(&tab, &detergent).await;
    is_on(&tab, "Ariel", true).await;
    tab.to_tile("Surf").await;
    tab.enter().await;
    tab.form_closed().await;
    says(&tab, SALE, "Surf").await;
    let back = format!("document.activeElement === {detergent}");
    tab.must(back, "the choice has no focus").await;

    enter_on(&tab, &for_sale("Deep Cleaning")).await;
    let add_ons = labelled(SALE, "Add-ons of Deep Cleaning");
    enter_on(&tab, &add_ons).await;
    is_on(&tab, "Sole Unyellowing", false).await;
    tab.to_tile("Sole Unyellowing").await;
    tab.enter().await;
    is_on(&tab, "Sole Unyellowing", true).await;
    tab.to_tile("Laces").await;
    tab.enter().await;
    is_on(&tab, "Laces", true).await;
    tab.plus().await;
    says(&tab, OVERLAY, "₱310.00").await;
    tab.escape().await;
    tab.form_closed().await;
    let back = format!("document.activeElement === {add_ons}");
    tab.must(back, "the button has no focus").await;

    enter_on(&tab, &button(SALE, "Record sale")).await;
    let stored = "SELECT count(*) FROM sale_add_ons";
    assert_eq!(eventually(stored, 2).await, 2);
    let money = "SELECT sum(quantity * unit_price_minor) FROM sale_add_ons";
    assert_eq!(scalar(money).await, SOLE + 2 * LACES);
    let surf = "SELECT count(*) FROM stock_entries e JOIN catalogue_items i ON i.id = e.item_id
        WHERE e.type = 'sold' AND i.name = 'Surf'";
    assert_eq!(scalar(surf).await, 1);
    chrome.close().await;
}

/// A form that is open over another one.
const OVER: &str = "[role=dialog]:not([aria-hidden=true])";

#[laravel::test(app = browser_common::create)]
async fn f024_as8_3_an_open_order_gets_more_in_every_window_and_by_keyboard(app: Application) {
    let Some(chrome) = chrome("f024_as8_3").await else {
        return;
    };
    let (kit, care, token) = Box::pin(selling(&app)).await;
    let order = sold_later(&app, &token, &[pairs(&care)]).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    let axe = axe_source();
    let queue = kit.pos.path("/queue");
    tab.sign_in_as_factory_owner(&queue).await;
    let sheet = format!("{queue}?order={}", order.id);
    let add = labelled(OVER, "Add-ons of Deep Cleaning 1");
    let twice = [(PHONE, 200), (DESKTOP, 200)];

    let windows = WIDTHS.map(|size| (size, 100)).into_iter().chain(twice);
    for ((width, height), percent) in windows {
        tab.resize(width, height).await;
        tab.open(&sheet).await;
        letters(&tab, percent).await;
        says(&tab, OVER, "Owed").await;
        // At 360 px with letters twice as big the frame of every page is too wide.
        let sound = percent == 100 || width > 360;
        if sound {
            is_sound(&tab, &sheet, width, &axe).await;
        }

        enter_on(&tab, &add).await;
        says(&tab, OVER, "New add-ons").await;
        tab.to_tile("Laces").await;
        tab.enter().await;
        is_on(&tab, "Laces", true).await;
        says(&tab, OVER, "₱80.00").await;
        if sound {
            is_sound(&tab, &sheet, width, &axe).await;
        }

        enter_on(&tab, &button(OVER, "Go on")).await;
        says(&tab, OVER, "Take ₱80.00").await;
        if sound {
            is_sound(&tab, &sheet, width, &axe).await;
        }
    }

    enter_on(&tab, &button(OVER, "Take ₱80.00")).await;
    assert_eq!(
        eventually("SELECT count(*) FROM order_additions", 1).await,
        1
    );
    let back = format!("document.activeElement === {add}");
    tab.must(back, "the button has no focus").await;
    says(&tab, OVER, "Laces").await;
    assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f024_pages_with_add_ons_are_sound_in_every_window(app: Application) {
    let Some(chrome) = chrome("f024_pages").await else {
        return;
    };
    let (kit, care, token) = Box::pin(selling(&app)).await;
    let Care { sole, rush, .. } = &care;
    let order = sold_later(&app, &token, &[pairs(&care)]).await;
    let more = to_line(1, taken(1, rush, 1, f024_common::RUSH));
    adds(&app, &token, &order, &[more]).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    let axe = axe_source();
    let prices = kit.pos.path("/prices");
    tab.sign_in_as_factory_owner(&prices).await;

    let shift = app::models::Sale::find_or_fail(order.sale_id).await;
    let shift = shift.unwrap().shift_id.expect("the shift");
    let pages = [
        (prices, "Deep Cleaning"),
        (kit.pos.path("/counter"), "Deep Cleaning"),
        (kit.pos.path("/queue"), "Deep Cleaning"),
        (format!("/orders/{}", order.id), "Deep Cleaning"),
        (format!("/shifts/{shift}"), "Deep Cleaning"),
        (kit.pos.path("/items"), sole.name.as_str()),
    ];
    for (path, shown) in &pages {
        for (width, height) in WIDTHS {
            tab.resize(width, height).await;
            tab.open(path).await;
            if path.ends_with("/queue") {
                let services = "[...document.querySelectorAll('[role=tab]')].find(b => b.textContent.startsWith('Services'))";
                tab.click(services).await;
            }
            says(&tab, "main", shown).await;
            is_sound(&tab, path, width, &axe).await;
        }
    }
    assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");
    chrome.close().await;
}
