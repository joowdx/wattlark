//! 028 in a real browser: the owner's queues are set up, shoes go through their steps one by one and
//! go home in parts, and Sale has the order of the owner.

use crate::browser_common;
use crate::f028_orders;

use browser_common::*;
use f028_orders::Orders;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn row(number: i64) -> String {
    q(&format!("[data-order=\"{number}\"]"))
}

/// The step `name` of the queue on the page has the order `number`.
fn under(name: &str, number: i64) -> String {
    format!(
        "[...document.querySelectorAll('[data-stage]')].some((s) => s.querySelector('h2').textContent.trim().startsWith({name:?}) && s.querySelector('[data-order=\"{number}\"]'))"
    )
}

fn shows(text: &str) -> String {
    format!("document.body.innerText.includes({text:?})")
}

/// The tab whose name starts with `name`.
fn queue_tab(name: &str) -> String {
    format!(
        "[...document.querySelectorAll('[role=tab]')].find((t) => t.textContent.startsWith({name:?}))"
    )
}

/// A thing in the list of `scope` whose line has `text`.
fn line_of(scope: &str, text: &str) -> String {
    format!(
        "[...document.querySelectorAll('{scope} :is(li button, label)')].find((l) => l.textContent.includes({text:?}))"
    )
}

/// No finding of axe, nothing past the side and no small target, also at 360 px.
async fn reads_well(tab: &Tab, axe: &str, what: &str) {
    for (width, height) in [DESKTOP, PHONE] {
        tab.resize(width, height).await;
        tab.still().await;
        tab.fits(what, width).await;
        tab.axe_clean(what, axe).await;
        assert_eq!(tab.small_targets().await, json!([]), "{what} at {width}");
    }
}

#[laravel::test(app = browser_common::create)]
async fn f028_as1_2_a_queue_gets_its_own_name_and_steps_on_the_page(app: Application) {
    let Some(chrome) = chrome("f028_as1_2_queue_setup").await else {
        return;
    };
    let o = Orders::on(&app).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in_as_factory_owner(&o.kit().pos.path("/queues"))
        .await;
    let axe = axe_source();
    reads_well(&tab, &axe, "the queues").await;

    tab.open_form(&button("main", "Edit Shoes"), "Edit Shoes")
        .await;
    tab.fill("#queue-name", "Shoe care").await;
    tab.click(&button(OVERLAY, "Add step")).await;
    tab.must("document.activeElement.name === 'steps'", "no new step")
        .await;
    tab.type_keys("Polishing").await;
    tab.click(&button(OVERLAY, "Move Polishing up")).await;
    tab.must(shows("Polishing, now 2 of 3"), "the step did not move")
        .await;
    reads_well(&tab, &axe, "the form of a queue").await;
    tab.click(&button(OVERLAY, "Save")).await;
    tab.form_closed().await;
    let steps = "[...document.querySelectorAll('[aria-label=\"Steps of Shoe care\"] li')].map((l) => l.textContent.trim()).join()";
    tab.must(
        format!("{steps} === 'To do,Cleaning,Polishing,Drying,Ready,Released'"),
        "the steps are not saved",
    )
    .await;
    assert_eq!(tab.csp_violations(), Vec::<String>::new());
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f028_as3_5_three_pairs_go_one_by_one_and_then_all_on_the_page(app: Application) {
    let Some(chrome) = chrome("f028_as3_5_one_by_one").await else {
        return;
    };
    let o = Orders::on(&app).await;
    o.sold(1, &[o.pairs(3)]).await;
    o.sold(2, &[o.washes(1), o.irons(1)]).await;
    for name in ["Bags and backpacks", "Carpets and rugs"] {
        let queue = f028_orders::queue(o.kit(), name, &["To do"]).await;
        let line = f028_orders::goes_to(o.irons(1), &queue);
        o.sold(if name.starts_with('B') { 3 } else { 4 }, &[line])
            .await;
    }
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    let page = format!("{}?in={}", o.kit().pos.path("/queue"), o.shoes.queue.id);
    tab.sign_in_as_factory_owner(&page).await;
    let axe = axe_source();
    tab.must(under("To do", 1), "the pairs are not to do").await;
    reads_well(&tab, &axe, "the queue Shoes").await;

    tab.open_form(&button("main", "Start, order 1"), "Order 1")
        .await;
    tab.must(shows("Which one goes to Cleaning?"), "it does not ask")
        .await;
    reads_well(&tab, &axe, "which one").await;
    tab.click(&line_of(OVERLAY, "Shoe cleaning 1")).await;
    tab.form_closed().await;
    tab.must(under("Cleaning", 1), "pair 1 is not in Cleaning")
        .await;
    tab.must(under("To do", 1), "the others are not to do")
        .await;
    reads_well(&tab, &axe, "an order in two steps").await;

    tab.open_form(&button("main", "Start, order 1"), "Order 1")
        .await;
    tab.click(&button(OVERLAY, "All 2")).await;
    tab.form_closed().await;
    tab.must(format!("!{}", under("To do", 1)), "some are to do")
        .await;
    let undo = button("[data-step-done]", "Undo");
    tab.must(format!("!!{undo}"), "All has no way back").await;
    tab.click(&undo).await;
    tab.must(under("To do", 1), "All is not undone").await;
    tab.must(under("Cleaning", 1), "pair 1 went back too").await;

    let last = queue_tab("Carpets and rugs");
    tab.click(&last).await;
    tab.must(under("To do", 4), "the last tab is not open")
        .await;
    tab.must(
        format!("(({{ left, right }}) => left >= 0 && right <= innerWidth)({last}.getBoundingClientRect()) && {last}.closest('[role=tablist]').parentElement.scrollLeft > 0"),
        "the tabs did not move to the last one",
    )
    .await;
    assert_eq!(tab.csp_violations(), Vec::<String>::new());
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f028_as4_2_an_order_goes_home_in_parts_on_the_page(app: Application) {
    let Some(chrome) = chrome("f028_as4_2_in_parts").await else {
        return;
    };
    let o = Orders::on(&app).await;
    let to_ready = |piece| {
        let thing = [f028_orders::item(1, piece)];
        ["To do", "Cleaning", "Drying"]
            .windows(2)
            .map(|step| f028_orders::goes(&o.shoes, step[0], step[1], &thing))
            .chain([f028_orders::goes(&o.shoes, "Drying", "Ready", &thing)])
            .collect::<Vec<Value>>()
    };
    o.sold(1, &[o.pairs(2), o.washes(1)]).await;
    o.marked(1, &to_ready(1)).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    let page = format!("{}?in={}", o.kit().pos.path("/queue"), o.shoes.queue.id);
    tab.sign_in_as_factory_owner(&page).await;
    let axe = axe_source();

    tab.open_form(&button("main", "Release, order 1"), "Order 1")
        .await;
    tab.must(shows("What goes home now?"), "it does not ask")
        .await;
    tab.must(
        format!("!!{}", button(OVERLAY, "Release 1 of 3")),
        "not only the pair that is ready is ticked",
    )
    .await;
    reads_well(&tab, &axe, "what goes home").await;
    tab.click(&button(OVERLAY, "Release 1 of 3")).await;
    tab.form_closed().await;

    // The load is not packed, so it asks why.
    tab.open_form(&row(1), "Order 1").await;
    reads_well(&tab, &axe, "an order that is partly out").await;
    tab.click(&button(OVERLAY, "Release some")).await;
    tab.click(&line_of(OVERLAY, "Wash")).await;
    tab.click(&button(OVERLAY, "Release 1 of 2")).await;
    tab.must(shows("Why is it released now?"), "it does not ask why")
        .await;
    reads_well(&tab, &axe, "why it goes home").await;
    tab.fill(&format!("{OVERLAY} [name=reason]"), "Taken home wet")
        .await;
    tab.click(&button(OVERLAY, "Release anyway")).await;
    tab.form_closed().await;
    assert_eq!(o.left(1).await, 1);

    tab.open_form(&row(1), "Order 1").await;
    tab.click(&button(OVERLAY, "Release")).await;
    tab.fill(&format!("{OVERLAY} [name=reason]"), "She takes them so")
        .await;
    tab.click(&button(OVERLAY, "Release anyway")).await;
    tab.form_closed().await;
    tab.must(under("Released", 1), "the order is not released")
        .await;
    assert_eq!(o.left(1).await, 0);
    assert_eq!(tab.csp_violations(), Vec::<String>::new());
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f028_as6_1_the_owner_orders_what_is_on_sale_on_the_page(app: Application) {
    let Some(chrome) = chrome("f028_as6_1_kind_order").await else {
        return;
    };
    let o = Orders::on(&app).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in_as_factory_owner(&o.kit().pos.path("/prices"))
        .await;
    let axe = axe_source();
    tab.open_form(&button("main", "Order"), "Order on Sale")
        .await;
    tab.click(&button(OVERLAY, "Move Services up")).await;
    for _ in 0..2 {
        tab.enter().await;
    }
    tab.must(shows("Services, now 1 of 5"), "Services is not first")
        .await;
    reads_well(&tab, &axe, "the order of the kinds").await;
    tab.click(&button(OVERLAY, "Save")).await;
    tab.form_closed().await;

    tab.open(&o.kit().pos.path("/counter")).await;
    let place = |name: &str| {
        format!("document.querySelector('[aria-label=\"New sale\"]').innerText.indexOf({name:?})")
    };
    let (shoes, wash) = (place("Shoe cleaning"), place("Wash"));
    tab.must(
        format!(
            "{shoes} >= 0 && {shoes} < {wash} && {wash} < {}",
            place("Fresh pair")
        ),
        "the counter does not start with the services",
    )
    .await;
    assert_eq!(tab.csp_violations(), Vec::<String>::new());
    chrome.close().await;
}
