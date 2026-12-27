//! 016 User Story 1 in a real browser: a form opens over the page it belongs to, the page behind
//! stays where it was, and nothing typed is lost by accident. The Price list stands for every
//! page: they all open their forms with the one `FormOverlay`.

use crate::browser_common;

use app::models::CatalogueItem;
use browser_common::*;
use chromiumoxide::cdp::browser_protocol::page::AddScriptToEvaluateOnNewDocumentParams;
use laravel::testing::prelude::*;

const PRICES: &str = "SELECT count(*) FROM item_prices";
const ITEMS: &str = "SELECT count(*) FROM catalogue_items";
const THROW_AWAY: &str = "Throw away your changes?";
const FOCUS: &str = "document.activeElement";

/// The owner on a shop's Price list of 30 items, in a window of this size.
struct Page {
    chrome: Chrome,
    server: Server,
    tab: Tab,
    items: Vec<CatalogueItem>,
    path: String,
}

async fn open_price_list(app: &Application, name: &str, size: (i64, i64)) -> Option<Page> {
    let chrome = chrome(name).await?;
    let t = Api::with_owner(app).await;
    let f = seed(&t).await;
    let items = price_list(f.shop, t.owner().id, 30).await;
    t.clock.advance(60_000);
    let server = serve(app).await;
    let tab = chrome.tab(&server, size).await;
    let path = format!("/shops/{}/prices", f.shop);
    tab.sign_in(&path).await;
    Some(Page {
        chrome,
        server,
        tab,
        items,
        path,
    })
}

impl Page {
    fn add(&self) -> String {
        button("main", "Add item")
    }

    /// An item halfway down the list, its Edit button and the name of its form.
    fn halfway(&self) -> (&CatalogueItem, String, String) {
        let item = &self.items[14];
        (
            item,
            item_button(item, "Edit"),
            format!("Edit {}", item.name),
        )
    }

    fn field(&self, item: &CatalogueItem, of: &str) -> String {
        format!("[id=\"item-{}-{of}\"]", item.id)
    }

    async fn value(&self, field: &str) -> serde_json::Value {
        self.tab.js(format!("{}?.value", q(field))).await
    }

    async fn focused(&self, el: &str, what: &str) {
        self.tab
            .must(
                format!("{FOCUS} === ({el})"),
                &format!("{what} has no focus"),
            )
            .await;
    }
}

#[laravel::test(app = browser_common::create)]
async fn f016_as1_1_a_form_opens_over_a_page_that_does_not_move(app: Application) {
    let Some(page) = open_price_list(&app, "f016_as1_1", DESKTOP).await else {
        return;
    };
    let tab = &page.tab;
    let (_, edit, title) = page.halfway();
    for (opener, title) in [(page.add(), "Add item".to_owned()), (edit, title)] {
        tab.bring_to_centre(&opener).await;
        let before = tab.places().await;
        tab.open_form(&opener, &title).await;
        assert_eq!(tab.places().await, before, "{title}: the page moved");
        let dimmed = tab
            .js("(e => { const r = e.getBoundingClientRect();
                   return r.width >= innerWidth && r.height >= innerHeight
                     && !/, 0\\)$|transparent/.test(getComputedStyle(e).backgroundColor); })
                 (document.querySelector('[data-slot=dialog-overlay]'))")
            .await;
        assert_eq!(dimmed, true, "{title}: the page is not dimmed");
        tab.click(&button(OVERLAY, "Cancel")).await;
        tab.form_closed().await;
        assert_eq!(tab.places().await, before, "{title}: moved on closing");
    }
    page.chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f016_as1_2_a_pop_up_when_wide_and_a_sheet_on_a_phone(app: Application) {
    let Some(page) = open_price_list(&app, "f016_as1_2", DESKTOP).await else {
        return;
    };
    let tab = &page.tab;
    let place = format!(
        "(r => [r.left, innerWidth - r.right, r.top, innerHeight - r.bottom].map(Math.round))
         ({}.getBoundingClientRect())",
        q(OVERLAY)
    );
    tab.open_form(&page.add(), "Add item").await;
    let at = tab.js(&place).await;
    let [left, right, top, bottom] = [0, 1, 2, 3].map(|i| at[i].as_i64().unwrap());
    assert!(left > 0 && (left - right).abs() <= 1, "not centred: {at}");
    assert!(top > 0 && (top - bottom).abs() <= 1, "not centred: {at}");
    tab.click(&button(OVERLAY, "Cancel")).await;
    tab.form_closed().await;

    tab.resize(PHONE.0, PHONE.1).await;
    tab.open(&page.path).await;
    tab.open_form(&page.add(), "Add item").await;
    let at = tab.js(&place).await;
    let [left, right, top, bottom] = [0, 1, 2, 3].map(|i| at[i].as_i64().unwrap());
    assert_eq!((left, right, bottom), (0, 0, 0), "not a bottom sheet: {at}");
    assert!(top > 0, "covers the whole screen: {at}");
    page.chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f016_as1_3_a_saved_form_closes_where_the_owner_was(app: Application) {
    let Some(page) = open_price_list(&app, "f016_as1_3", DESKTOP).await else {
        return;
    };
    let tab = &page.tab;
    let (item, edit, title) = page.halfway();
    tab.open_form(&edit, &title).await;
    let scrolled = "document.querySelector('main').scrollTop";
    let before = tab.js(scrolled).await;
    assert!(before.as_f64().unwrap() > 0.0, "not scrolled");
    tab.fill(&page.field(item, "price"), "75").await;
    tab.click(&button(OVERLAY, "Save")).await;
    tab.form_closed().await;
    let shown = format!(
        "document.getElementById('item-{}').textContent.includes('75.00')",
        item.id
    );
    tab.must(shown, "the new price is not on the page").await;
    assert_eq!(tab.js(scrolled).await, before);
    tab.in_view(&edit, "the item").await;
    page.focused(&edit, "Edit").await;
    page.chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f016_as1_4_a_mistake_keeps_the_form_and_what_was_typed(app: Application) {
    let Some(page) = open_price_list(&app, "f016_as1_4", DESKTOP).await else {
        return;
    };
    let tab = &page.tab;
    tab.open_form(&page.add(), "Add item").await;
    tab.choose("item-kind", "Service").await;
    tab.fill("#item-name", "Folding").await;
    tab.fill("#item-price", "sixty").await;
    tab.click(&button(OVERLAY, "Add the item")).await;
    let message = "document.querySelector('#item-price').closest('[data-slot=field]')
        .querySelector('[role=alert]')?.textContent.length > 0";
    tab.must(message, "no message at the price").await;
    page.focused(&q("#item-price"), "the mistake").await;
    assert_eq!(page.value("#item-name").await, "Folding");
    assert_eq!(page.value("#item-price").await, "sixty");
    assert_eq!(scalar(ITEMS).await, 30);

    tab.fill("#item-price", "60").await;
    tab.click(&button(OVERLAY, "Add the item")).await;
    tab.form_closed().await;
    assert_eq!(scalar(ITEMS).await, 31);
    page.chrome.close().await;
}

/// The ways out of a form that ask first when something in it was changed.
async fn leave_by(tab: &Tab, way: &str) {
    match way {
        "the close button" => tab.click(&button(OVERLAY, "Close")).await,
        "Escape" => tab.escape().await,
        _ => tab.press_beside().await,
    }
}

const WAYS: [&str; 3] = ["the close button", "Escape", "beside it"];

#[laravel::test(app = browser_common::create)]
async fn f016_as1_5_an_unchanged_form_closes_and_saves_nothing(app: Application) {
    let Some(page) = open_price_list(&app, "f016_as1_5", DESKTOP).await else {
        return;
    };
    let tab = &page.tab;
    let (_, edit, title) = page.halfway();
    tab.hold_writes(0).await;
    for way in WAYS {
        tab.open_form(&edit, &title).await;
        leave_by(tab, way).await;
        tab.form_closed().await;
        page.focused(&edit, way).await;
    }
    tab.open_form(&edit, &title).await;
    tab.click(&button(OVERLAY, "Cancel")).await;
    tab.form_closed().await;
    page.focused(&edit, "Cancel").await;
    assert_eq!(tab.js("window.__writes").await, json!([]));
    page.chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f016_as1_6_a_changed_form_asks_before_it_throws_away(app: Application) {
    let Some(page) = open_price_list(&app, "f016_as1_6", DESKTOP).await else {
        return;
    };
    let tab = &page.tab;
    let (item, edit, title) = page.halfway();
    let price = page.field(item, "price");
    for way in WAYS {
        tab.open_form(&edit, &title).await;
        tab.fill(&price, "99").await;
        leave_by(tab, way).await;
        tab.asks(THROW_AWAY).await;
        tab.answer("Keep editing").await;
        assert!(tab.form_is_open().await, "{way}: closed all the same");
        assert_eq!(page.value(&price).await, "99", "{way}");
        tab.still().await;
        leave_by(tab, way).await;
        tab.asks(THROW_AWAY).await;
        tab.answer("Throw away").await;
        tab.form_closed().await;
        page.focused(&edit, way).await;
    }
    tab.open_form(&edit, &title).await;
    assert_eq!(page.value(&price).await, "60.00", "it was thrown away");
    tab.fill(&price, "99").await;
    tab.click(&button(OVERLAY, "Cancel")).await;
    tab.form_closed().await;
    assert_eq!(scalar(PRICES).await, 30);
    page.chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f016_as1_7_title_and_buttons_stay_in_view(app: Application) {
    let Some(page) = open_price_list(&app, "f016_as1_7", DESKTOP).await else {
        return;
    };
    let tab = &page.tab;
    // 320 px is also about what a phone's keyboard leaves.
    for (width, height) in [(1280, 320), (360, 320)] {
        tab.resize(width, 800).await;
        tab.open(&page.path).await;
        tab.open_form(&page.add(), "Add item").await;
        tab.choose("item-kind", "Product").await;
        tab.fill("#item-low", "4").await;
        tab.resize(width, height).await;
        let scrolls = "(e => e.scrollHeight > e.clientHeight + 40)(document.querySelector('[data-overlay-body]'))";
        tab.must(scrolls, "the fields do not scroll").await;
        let what = format!("{width}x{height}: the field in use when the keyboard opens");
        tab.in_view(&q("#item-low"), &what).await;
        for field in ["#item-name", "#item-low"] {
            tab.fill(field, "5").await;
            for (what, el) in [
                ("the field", q(field)),
                ("the title", q(&format!("{OVERLAY} [data-slot$=-title]"))),
                ("Save", button(OVERLAY, "Add the item")),
                ("Cancel", button(OVERLAY, "Cancel")),
            ] {
                tab.in_view(&el, &format!("{width}x{height}, {field}: {what}"))
                    .await;
            }
        }
    }
    page.chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f016_us1_save_pressed_twice_sends_once_and_nothing_closes_it(app: Application) {
    let Some(page) = open_price_list(&app, "f016_us1_twice", DESKTOP).await else {
        return;
    };
    let tab = &page.tab;
    tab.hold_writes(1_000).await;
    tab.open_form(&page.add(), "Add item").await;
    tab.choose("item-kind", "Service").await;
    tab.fill("#item-name", "Folding").await;
    tab.fill("#item-price", "60").await;
    tab.double_click(&button(OVERLAY, "Add the item")).await;
    for way in ["Escape", "beside it"] {
        leave_by(tab, way).await;
        assert!(tab.form_is_open().await, "{way} closed it while saving");
    }
    tab.form_closed().await;
    assert_eq!(tab.js("window.__writes.length").await, 1);
    assert_eq!(scalar(ITEMS).await, 31);

    // Enter in a field saves too.
    tab.open_form(&page.add(), "Add item").await;
    tab.choose("item-kind", "Service").await;
    tab.fill("#item-price", "40").await;
    tab.fill("#item-name", "Ironing").await;
    tab.enter().await;
    tab.form_closed().await;
    assert_eq!(scalar(ITEMS).await, 32);
    page.chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f016_us1_a_form_that_does_not_arrive_keeps_what_was_typed(app: Application) {
    let Some(mut page) = open_price_list(&app, "f016_us1_unreached", DESKTOP).await else {
        return;
    };
    let add = page.add();
    page.tab.open_form(&add, "Add item").await;
    page.tab.choose("item-kind", "Service").await;
    page.tab.fill("#item-price", "60").await;
    page.tab.fill("#item-name", "Folding").await;
    page.server.cut();
    page.tab.click(&button(OVERLAY, "Add the item")).await;
    let told = format!(
        "{}.textContent.includes('Not saved. The server could not be reached.')",
        q(OVERLAY)
    );
    page.tab.must(told, "it does not say so").await;
    assert_eq!(page.value("#item-name").await, "Folding");
    assert_eq!(page.value("#item-price").await, "60");
    assert_eq!(scalar(ITEMS).await, 30);

    page.server.resume().await;
    page.tab.click(&button(OVERLAY, "Add the item")).await;
    page.tab.form_closed().await;
    assert_eq!(scalar(ITEMS).await, 31);
    page.chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f016_us1_back_goes_to_the_page_before(app: Application) {
    let Some(page) = open_price_list(&app, "f016_us1_back", DESKTOP).await else {
        return;
    };
    let tab = &page.tab;
    let before = page.path.replace("/prices", "/machines");
    tab.open(&before).await;
    tab.click(
        "[...document.querySelectorAll('main nav a')].find(a => a.textContent.trim() === 'Prices')",
    )
    .await;
    tab.must(format!("location.pathname === {:?}", page.path), "no list")
        .await;
    tab.open_form(&page.add(), "Add item").await;
    tab.fill("#item-name", "Folding").await;
    tab.js("history.back()").await;
    tab.must(format!("location.pathname === {before:?}"), "not back")
        .await;
    tab.form_closed().await;
    page.chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f016_us1_a_refresh_behind_keeps_what_was_typed(app: Application) {
    let Some(page) = open_price_list(&app, "f016_us1_refresh", DESKTOP).await else {
        return;
    };
    let tab = &page.tab;
    // The page asks for its frame again every 30 seconds; here, twice a second.
    tab.page
        .execute(AddScriptToEvaluateOnNewDocumentParams::new(
            "{ const every = window.setInterval; window.setInterval = (f, ms, ...rest) => every(f, ms === 30000 ? 500 : ms, ...rest); }",
        ))
        .await
        .expect("the quicker clock");
    tab.open(&page.path).await;
    tab.open_form(&page.add(), "Add item").await;
    tab.fill("#item-name", "Folding").await;
    tab.js("performance.clearResourceTimings()").await;
    let refreshed = format!(
        "performance.getEntriesByType('resource').filter(e => new URL(e.name).pathname === {:?}).length >= 2",
        page.path
    );
    tab.must(refreshed, "the page did not refresh").await;
    assert!(tab.form_is_open().await);
    assert_eq!(page.value("#item-name").await, "Folding");
    page.focused(&q("#item-name"), "the name").await;
    page.chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f016_us1_nothing_slides_with_reduced_motion(app: Application) {
    let Some(page) = open_price_list(&app, "f016_us1_motion", PHONE).await else {
        return;
    };
    let tab = &page.tab;
    tab.reduce_motion().await;
    tab.js(format!("({}).click()", page.add())).await;
    let there = format!(
        "{}?.getBoundingClientRect().bottom === innerHeight",
        q(OVERLAY)
    );
    let took = tab
        .wait_for(there, std::time::Duration::from_millis(400))
        .await;
    assert!(took.is_some(), "it slides in");
    let moving = "document.getAnimations().filter(a => a.playState === 'running').length";
    assert_eq!(tab.js(moving).await, 0);
    page.chrome.close().await;
}

/// Short windows, so that the pages of the other forms scroll as well.
const SHORT: [(i64, i64); 2] = [(1280, 480), (360, 560)];

/// Runs `check` with every form's page open, at both sizes; the text says which form and size.
async fn at_every_form(app: &Application, name: &str, check: impl AsyncFn(&Tab, &OwnerForm, &str)) {
    let Some(chrome) = chrome(name).await else {
        return;
    };
    let t = Api::with_owner(app).await;
    let f = seed(&t).await;
    let forms = owner_forms(&f).await;
    let server = serve(app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in("/system").await;
    for (width, height) in SHORT {
        tab.resize(width, height).await;
        for form in &forms {
            tab.open(&form.path).await;
            check(&tab, form, &format!("{} at {width}", form.title)).await;
        }
    }
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f016_as4_1_every_form_opens_over_the_page(app: Application) {
    at_every_form(&app, "f016_as4_1", async |tab, form, what| {
        tab.hold_writes(0).await;
        assert!(!tab.form_is_open().await, "{what}: opened by itself");
        tab.open_form(&form.opener, &form.title).await;
        let first = q(&format!("{OVERLAY} {}", form.fields[0]));
        tab.must(
            format!("{FOCUS} === ({first})"),
            &format!("{what}: first field"),
        )
        .await;

        // Changed, it asks before it closes; Cancel is the answer itself.
        let needs = format!("{OVERLAY} {}", form.needs);
        tab.fill(&needs, form.typed).await;
        tab.escape().await;
        tab.asks(THROW_AWAY).await;
        tab.answer("Keep editing").await;
        let value = tab.js(format!("{}?.value", q(&needs))).await;
        assert_eq!(value, form.typed, "{what}");
        tab.still().await;
        leave(tab, form).await;
        tab.must(
            format!("{FOCUS} === ({})", form.opener),
            &format!("{what}: the focus did not go back"),
        )
        .await;
        assert_eq!(tab.js("window.__writes").await, json!([]), "{what}: wrote");
    })
    .await;
}

/// Presses the form's own way out after something was typed.
async fn leave(tab: &Tab, form: &OwnerForm) {
    tab.click(&button(OVERLAY, form.way_out())).await;
    if form.done {
        tab.asks(THROW_AWAY).await;
        tab.answer("Throw away").await;
    }
    tab.form_closed().await;
}

#[laravel::test(app = browser_common::create)]
async fn f016_sc008_nothing_behind_a_form_changes_place(app: Application) {
    at_every_form(&app, "f016_sc008", async |tab, form, what| {
        tab.bring_to_centre(&form.opener).await;
        let before = tab.places().await;
        tab.open_form(&form.opener, &form.title).await;
        assert_eq!(tab.places().await, before, "{what}: the page moved");
        tab.fill(&format!("{OVERLAY} {}", form.needs), form.typed)
            .await;
        leave(tab, form).await;
        assert_eq!(tab.places().await, before, "{what}: moved on closing");
    })
    .await;
}

/// A button that the page's edge cuts off stays cut off: giving it the focus back scrolls nothing.
#[laravel::test(app = browser_common::create)]
async fn f016_sc008_a_button_cut_off_by_the_edge_stays_there(app: Application) {
    let Some(page) = open_price_list(&app, "f016_sc008_edge", DESKTOP).await else {
        return;
    };
    let tab = &page.tab;
    let (_, edit, _) = page.halfway();
    tab.bring_to_centre(&edit).await;
    tab.js(format!(
        "(main => main.scrollTop += {edit}.getBoundingClientRect().top
             - main.getBoundingClientRect().bottom + 10)(document.querySelector('main'))"
    ))
    .await;
    tab.still().await;
    let before = tab.places().await;
    // A press by the mouse would first bring the button into view.
    tab.js(format!("{edit}.focus({{ preventScroll: true }})"))
        .await;
    tab.js(format!("{edit}.click()")).await;
    tab.must(format!("{} !== null", q(OVERLAY)), "no form")
        .await;
    tab.click(&button(OVERLAY, "Cancel")).await;
    tab.form_closed().await;
    page.focused(&edit, "Edit").await;
    assert_eq!(tab.places().await, before, "moved on closing");
    page.chrome.close().await;
}

/// One press opens it, and each field, word and button the form had in the page is in it.
#[laravel::test(app = browser_common::create)]
async fn f016_sc009_a_form_has_all_it_had_in_the_page(app: Application) {
    at_every_form(&app, "f016_sc009", async |tab, form, what| {
        tab.open_form(&form.opener, &form.title).await;
        for field in &form.fields {
            let there = format!("{} !== null", q(&format!("{OVERLAY} {field}")));
            assert_eq!(tab.js(there).await, true, "{what}: no {field}");
        }
        let words = tab
            .js(format!("{}.textContent", q(OVERLAY)))
            .await
            .to_string();
        let says = form.says;
        assert!(words.contains(says), "{what}: does not say {says:?}");
        let save = format!("({}) !== undefined", button(OVERLAY, form.save));
        assert_eq!(tab.js(save).await, true, "{what}: no {}", form.save);
    })
    .await;
}

/// AS4-1 as AS1-4: a mistake is told at its field and nothing is written.
#[laravel::test(app = browser_common::create)]
async fn f016_as4_1_a_mistake_keeps_every_form(app: Application) {
    let Some(chrome) = chrome("f016_as4_1_mistake").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let forms = owner_forms(&f).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in("/system").await;
    for form in &forms {
        tab.open(&form.path).await;
        tab.open_form(&form.opener, &form.title).await;
        let needs = q(&format!("{OVERLAY} {}", form.needs));
        tab.clear(&format!("{OVERLAY} {}", form.needs)).await;
        tab.type_keys(form.mistake).await;
        tab.click(&button(OVERLAY, form.save)).await;
        tab.must(
            format!(
                "{needs}.getAttribute('aria-invalid') === 'true'
                   && {needs}.closest('[data-slot=field]').querySelector('[role=alert]').textContent.length > 0
                   && {FOCUS} === {needs}"
            ),
            &format!("{}: no message at the field in use", form.title),
        )
        .await;
        assert!(tab.form_is_open().await, "{}: closed", form.title);
    }
    chrome.close().await;
}
