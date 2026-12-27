//! 021 US4 on the owner's Queue in a real browser: a service is started, finished and released
//! from its row, and a shop that tracks no service has the page as it was.

use crate::browser_common;
use crate::f021_common;

use app::actions::catalogue_items::ItemChanges;
use browser_common::*;
use f021_common::f018::f014::f010::PHONE_TOKEN;
use f021_common::f018::f014::*;
use f021_common::f018::{change, line};
use f021_common::photos::light_photo;
use f021_common::shoes::{Shoes, deliver, shoes};
use f021_common::{asking, with_photos};
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// A sale with the order `seq - 1`.
fn sale(f: &Shoes, seq: i64, lines: &[Value]) -> Value {
    let mut sale = f.sale(seq, lines, None);
    sale["data"]["order_number"] = json!(seq - 1);
    sale
}

fn cleaning(f: &Shoes) -> Value {
    asking(line(&f.sells.shoes, 1, 25_000, &[]), "no", "no", true)
}

fn wash(f: &Shoes) -> Value {
    line(&f.kit.pos.wash, 1, 6_000, &[])
}

fn row(number: i64) -> String {
    q(&format!("[data-order=\"{number}\"]"))
}

/// The step called `name` has the order `number`.
fn under(name: &str, number: i64) -> String {
    format!(
        "[...document.querySelectorAll('[data-stage]')].some((s) => s.querySelector('h2').textContent.trim().startsWith({name:?}) && s.querySelector('[data-order=\"{number}\"]'))"
    )
}

#[laravel::test(app = browser_common::create)]
async fn f021_as4_2_a_service_goes_through_its_steps_on_the_page(app: Application) {
    let Some(chrome) = chrome("f021_as4_2_steps").await else {
        return;
    };
    let f = shoes(&app).await;
    let mut in_a_queue = ItemChanges::default();
    in_a_queue.asked.tracked = Some(true);
    change(&f.kit, &f.sells.shoes, in_a_queue).await;
    let sold = sale(&f, 2, &[cleaning(&f)]);
    assert_eq!(outcomes(&app, &[sold]).await, ["stored"]);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    let queue = format!("{}?in={}", f.kit.pos.path("/queue"), f.kit.pos.shop.id);
    tab.sign_in_as_factory_owner(&queue).await;
    tab.must(under("To do", 1), "it is not to do").await;

    tab.click(&button("main", "Start, order 1")).await;
    tab.must(under("In progress", 1), "it is not started").await;
    let undo = button("[data-step-done]", "Undo");
    tab.must(format!("!!{undo}"), "Start has no way back").await;
    tab.click(&undo).await;
    tab.must(under("To do", 1), "Start is not undone").await;

    for (step, stage) in [
        ("Start", "In progress"),
        ("Done", "Ready"),
        ("Release", "Released"),
    ] {
        let press = button("main", &format!("{step}, order 1"));
        tab.must(format!("{press} && !{press}.disabled"), step)
            .await;
        tab.click(&press).await;
        tab.must(under(stage, 1), stage).await;
    }
    assert_eq!(tab.csp_violations(), Vec::<String>::new());
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f021_as4_3_the_two_parts_at_two_widths(app: Application) {
    let Some(chrome) = chrome("f021_as4_3_widths").await else {
        return;
    };
    let _disk = storage::fake("service-photos").unwrap();
    let axe = axe_source();
    let f = shoes(&app).await;
    let picture = light_photo(400, 300);
    let asked = asking(cleaning(&f), "required", "no", true);
    let with_photo = with_photos(asked, &[(&picture, 1_000)]);
    let sales = [
        sale(&f, 2, &[wash(&f), with_photo]),
        sale(&f, 3, &[cleaning(&f)]),
        sale(&f, 4, &[wash(&f)]),
        sale(&f, 5, &[cleaning(&f)]),
    ];
    assert_eq!(outcomes(&app, &sales).await, ["stored"; 4]);
    deliver(&app, PHONE_TOKEN, 2, &picture)
        .await
        .assert_status(201);
    let steps = ["started", "finished", "released"].map(step);
    let marked = f.ana.record(6, "queue", f.from + MINUTE, marks(5, &steps));
    assert_eq!(outcomes(&app, &[marked]).await, ["stored"]);

    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    let queue = f.kit.pos.path("/queue");
    tab.sign_in_as_factory_owner(&queue).await;
    for (width, height) in [PHONE, DESKTOP] {
        tab.resize(width, height).await;
        tab.open(&queue).await;
        let clean = async |what: &str| {
            tab.still().await;
            tab.fits(what, width).await;
            tab.axe_clean(what, &axe).await;
            assert_eq!(tab.small_targets().await, json!([]), "{what} at {width}");
        };
        tab.must(
            format!("{}.textContent.includes('Services · To do')", row(1)),
            "the laundry does not say what its services do",
        )
        .await;
        clean("the laundry").await;

        tab.click(&choice("Services 2")).await;
        tab.must(
            format!("{}?.querySelector('img')?.naturalWidth > 0", row(1)),
            "no photo in the row",
        )
        .await;
        tab.must(under("Released", 4), "no released order").await;
        clean("the services").await;
        tab.click(&button("main", "Show earlier")).await;
        tab.must(
            "document.querySelector('#stage-released').textContent.startsWith('Released 1')",
            "nothing earlier",
        )
        .await;
        clean("the services with those released earlier").await;

        tab.open_form(&row(1), "Order 1").await;
        clean("an order in both parts").await;
        tab.escape().await;
        tab.form_closed().await;
    }
    assert_eq!(tab.failed_loads().await, json!([]));
    assert_eq!(tab.csp_violations(), Vec::<String>::new());
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f021_as4_9_a_shop_without_a_tracked_service_has_no_choice(app: Application) {
    let Some(chrome) = chrome("f021_as4_9_no_choice").await else {
        return;
    };
    let f = shoes(&app).await;
    let sold = sale(&f, 2, &[wash(&f)]);
    assert_eq!(outcomes(&app, &[sold]).await, ["stored"]);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in_as_factory_owner(&f.kit.pos.path("/queue"))
        .await;
    tab.must(under("To wash", 1), "no order").await;
    tab.must("!document.querySelector('[role=tab]')", "there is a choice")
        .await;
    assert_eq!(tab.csp_violations(), Vec::<String>::new());
    chrome.close().await;
}

/// The choice of the part `label`, with its number.
fn choice(label: &str) -> String {
    format!("[...document.querySelectorAll('[role=tab]')].find((t) => t.textContent === '{label}')")
}
