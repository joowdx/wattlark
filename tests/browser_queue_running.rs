//! 017 US1 on the owner's Queue in a real browser: a machine that runs is not picked by mistake.

use crate::browser_common;
use crate::f017_common;

use app::models::MachineKind;
use browser_common::*;
use f017_common::{MIN, floor, machine, put_in, wash};
use laravel::testing::prelude::*;

const SHEET: &str = "[role=dialog]";

/// Its list stays open while the washer starts, so what the page shows is old.
#[laravel::test(app = browser_common::create)]
async fn f017_as1_10_a_washer_that_starts_while_the_list_is_open_is_asked_about(app: Application) {
    let Some(chrome) = chrome("f017_as1_10_starts").await else {
        return;
    };
    let f = floor(&app).await;
    let on = f.free(&f.washer2).await;
    let ana = f.sell(1, 0, Some("Ana")).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in_as_factory_owner(&f.p.path("/queue")).await;
    let row = q(&format!("[data-order=\"{}\"]", ana.number));

    tab.open_form(&row, &format!("Order {}", ana.number)).await;
    tab.click(&button(SHEET, "Put in a washer")).await;
    let washer2 = choice("Washer 2");
    tab.must(
        format!("{washer2}.textContent.includes('Idle')"),
        "not free",
    )
    .await;
    on.starts(f.now()).await;
    tab.click(&washer2).await;
    tab.must(shows("Washer 2 is running."), "it does not ask")
        .await;

    tab.click(&button(SHEET, "They are already in it")).await;
    tab.form_closed().await;
    tab.must(
        format!("{row}.textContent.includes('Washer 2, running')"),
        "it is not in the washer",
    )
    .await;
    assert_eq!(tab.csp_violations(), Vec::<String>::new());
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f017_as1_10_the_list_and_its_questions_at_two_widths(app: Application) {
    let Some(chrome) = chrome("f017_as1_10_widths").await else {
        return;
    };
    let axe = axe_source();
    let f = floor(&app).await;
    let on = f.free(&f.washer2).await;
    let washer3 = machine(&f.p.shop, "Washer 3", MachineKind::Washer).await;
    f.running(&washer3).await;
    let ben = f.sell(1, 0, Some("Ben")).await;
    let ana = f.sell(1, 0, Some("Ana")).await;
    f.marked(&ben, &[put_in(wash(1), &f.washer2)]).await;
    on.starts(f.now()).await;
    f.wait(MIN);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    let queue = f.p.path("/queue");
    tab.sign_in_as_factory_owner(&queue).await;
    let row = q(&format!("[data-order=\"{}\"]", ana.number));

    for (width, height) in [PHONE, DESKTOP] {
        tab.resize(width, height).await;
        tab.open(&queue).await;
        let clean = async |what: &str| {
            tab.still().await;
            tab.fits(what, width).await;
            tab.axe_clean(what, &axe).await;
            assert_eq!(tab.small_targets().await, json!([]), "{what} at {width}");
        };
        tab.open_form(&row, &format!("Order {}", ana.number)).await;
        tab.click(&button(SHEET, "Put in a washer")).await;
        tab.must(
            format!("{}?.textContent === 'Running'", q(&format!("{SHEET} h4"))),
            "the running ones have no heading",
        )
        .await;
        clean("the washers").await;
        tab.point_at(&choice("Washer 3")).await;
        clean("the washers with the mouse on one").await;
        for (name, asks) in [
            ("Washer 3", "Washer 3 is running."),
            ("Washer 2", "Washer 2 is running with 28 Ben."),
        ] {
            let asks = asks.replace("28", &ben.number.to_string());
            tab.click(&choice(name)).await;
            tab.must(shows(&asks), "it does not ask").await;
            clean(&asks).await;
            tab.click(&button(SHEET, "Back")).await;
        }
    }
    assert_eq!(tab.csp_violations(), Vec::<String>::new());
    chrome.close().await;
}

/// Its row in the list.
fn choice(machine: &str) -> String {
    q(&format!("{SHEET} [data-machine=\"{machine}\"]"))
}

/// The sheet's question is `title`.
fn shows(title: &str) -> String {
    format!("{}?.textContent === '{title}'", q(&format!("{SHEET} h3")))
}
