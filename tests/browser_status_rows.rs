//! 019 User Story 4 in a real browser: what is wrong on Status, once, with the button that solves
//! it, and fitting a meter without leaving the page.

use crate::browser_common;

use app::models::{Cycle, CycleClosing, IncompleteReason};
use app::services::DriverError;
use app::support::fake::Behaviour;
use browser_common::*;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const FIT: &str = "Fit a meter";
/// The way to that form from a machine without a meter.
const ADD: &str = "Add a meter";
const SAVE: &str = "Fit the meter";
const SECOND_MAC: &str = "AA:BB:CC:DD:EE:02";
const SECOND_IP: &str = "192.168.1.51";
const THIRD_MAC: &str = "AA:BB:CC:DD:EE:03";
const THIRD_IP: &str = "192.168.1.52";

const LOOK: &str = "main section[aria-labelledby=look-heading]";
const UNASSIGNED: &str = "main section[aria-labelledby=unassigned-heading]";

/// "Washer 1" with its meter, "Dryer 2" without one, and a meter on no machine.
struct Morning {
    f: Fixture,
    dryer: Uuid,
    spare: Uuid,
}

async fn a_morning(t: &Api) -> Morning {
    let f = seed(t).await;
    let dryer = t.create_machine(f.shop, "Dryer 2").await;
    let spare = a_meter(t, &f, SECOND_IP, SECOND_MAC, None).await;
    Morning { f, dryer, spare }
}

async fn a_meter(t: &Api, f: &Fixture, ip: &str, mac: &str, machine: Option<Uuid>) -> Uuid {
    t.meter_in(f.shop, f.account, (ip, mac), machine).await
}

/// A meter on no machine, told from the others by its 73 W.
async fn a_third_meter(t: &Api, f: &Fixture) -> Uuid {
    t.add_meter(THIRD_IP, THIRD_MAC).set(|p| p.power_w = 73.0);
    a_meter(t, f, THIRD_IP, THIRD_MAC, None).await
}

fn row_of(section: &str, id: Uuid) -> String {
    q(&format!("{section} [id$='-{id}']"))
}

/// What the closed list `#id` shows.
fn chosen(id: &str) -> String {
    format!("document.getElementById({id:?}).textContent")
}

/// The options of the list `#id`, which is left open.
async fn options(tab: &Tab, id: &str) -> Value {
    tab.click(&q(&format!("#{id}"))).await;
    tab.must(q("[role=option]") + " !== null", "no options")
        .await;
    tab.js("[...document.querySelectorAll('[role=option]')].map(o => o.textContent)")
        .await
}

async fn fitted(tab: &Tab, machine: &str) {
    tab.form_closed().await;
    let said = format!("document.body.textContent.includes('Meter fitted to {machine}.')");
    tab.must(said, "the page does not say what was fitted")
        .await;
    tab.must(
        "document.activeElement?.id === 'main'",
        "the focus is not on the page",
    )
    .await;
    assert_eq!(tab.js("window.__same_page").await, 1, "the page reloaded");
}

#[laravel::test(app = browser_common::create)]
async fn f019_as4_2_find_meter_opens_meters_with_the_form_open(app: Application) {
    let test = "f019_as4_2_find_meter_opens_meters_with_the_form_open";
    let Some(chrome) = chrome(test).await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = open_status(&chrome, &server, &f).await;

    f.meter
        .set(|p| p.behaviour = Behaviour::Fail(DriverError::Unreachable("unplugged".into())));
    let find = q(&format!("{LOOK} a[data-slot=button]"));
    let there = tab.wait_for(format!("{find} !== null"), GAP_WITHIN).await;
    assert!(there.is_some(), "no button in the row");
    assert_eq!(tab.js(format!("{find}.textContent")).await, "Find meter");
    tab.open_form(&find, ADD_METER).await;
    assert_eq!(
        tab.js("location.pathname").await,
        format!("/shops/{}/meters", f.shop)
    );
    chrome.close().await;
}

/// The whole way by keyboard.
#[laravel::test(app = browser_common::create)]
async fn f019_as4_4_a_meter_is_fitted_from_the_machine_without_one(app: Application) {
    let test = "f019_as4_4_a_meter_is_fitted_from_the_machine_without_one";
    let Some(chrome) = chrome(test).await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let m = a_morning(&t).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = open_status(&chrome, &server, &m.f).await;

    tab.tab_to(&button(LOOK, ADD)).await;
    tab.enter().await;
    tab.must(format!("{} !== null", q(OVERLAY)), "no form")
        .await;
    tab.still().await;
    let meter = chosen("fit-meter");
    tab.must(
        format!("/^Simulated P110M · \\d+ W$/.test({meter})"),
        "the meter is not told by its power",
    )
    .await;
    assert_eq!(tab.js(chosen("fit-machine")).await, "Dryer 2 · no meter");
    tab.tab_to(&button(OVERLAY, SAVE)).await;
    tab.enter().await;

    fitted(&tab, "Dryer 2").await;
    let gone = format!("{} === null && {} === null", q(LOOK), q(UNASSIGNED));
    tab.must(gone, "a row is still there").await;
    let on = format!(
        "SELECT COUNT(*) FROM machine_channels WHERE to_ms IS NULL AND machine_id = '{}' AND channel_id IN (SELECT id FROM meter_channels WHERE meter_id = '{}')",
        m.dryer, m.spare
    );
    assert_eq!(scalar(&on).await, 1);
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f019_as4_7_a_meter_is_fitted_from_its_own_row_to_a_machine_that_has_one(app: Application) {
    let test = "f019_as4_7_a_meter_is_fitted_from_its_own_row_to_a_machine_that_has_one";
    let Some(chrome) = chrome(test).await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let m = a_morning(&t).await;
    let third = a_third_meter(&t, &m.f).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = open_status(&chrome, &server, &m.f).await;

    let row = format!("{UNASSIGNED} [id='meter-{third}']");
    tab.open_form(&button(&row, "Choose machine"), FIT).await;
    let meter = tab.js(chosen("fit-meter")).await;
    assert!(
        meter
            .as_str()
            .unwrap()
            .starts_with("Simulated P110M · 73 W"),
        "{meter}"
    );
    let hint = "document.getElementById('fit-machine-hint')?.textContent ?? null";
    assert_eq!(tab.js(hint).await, Value::Null, "Dryer 2 has no meter");
    assert_eq!(
        options(&tab, "fit-machine").await,
        json!(["Dryer 2 · no meter", "Washer 1"])
    );
    tab.escape().await;
    tab.must("document.querySelector('[role=listbox]') === null", "open")
        .await;

    tab.choose("fit-machine", "Washer 1").await;
    assert_eq!(
        tab.js(hint).await,
        "Washer 1 is on Simulated P110M now, which comes off."
    );
    tab.click(&button(OVERLAY, SAVE)).await;

    fitted(&tab, "Washer 1").await;
    let came_off = format!(
        "{} !== null && {} === null && {} !== null",
        row_of(UNASSIGNED, m.f.device),
        row_of(UNASSIGNED, third),
        row_of(LOOK, m.dryer)
    );
    tab.must(came_off, "not the meter that came off").await;
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn a_meter_that_is_taken_meanwhile_leaves_the_list(app: Application) {
    let test = "a_meter_that_is_taken_meanwhile_leaves_the_list";
    let Some(chrome) = chrome(test).await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let m = a_morning(&t).await;
    a_third_meter(&t, &m.f).await;
    let washer = t.create_machine(m.f.shop, "Washer 9").await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = open_status(&chrome, &server, &m.f).await;

    let row = format!("{UNASSIGNED} [id='meter-{}']", m.spare);
    tab.open_form(&button(&row, "Choose machine"), FIT).await;
    let elsewhere = json!({ "channel_id": channel(m.spare).await });
    t.put(&format!("/api/machines/{washer}/channel"), elsewhere)
        .await
        .assert_ok();
    tab.click(&button(OVERLAY, SAVE)).await;

    let refused = "document.getElementById('fit-meter-error')?.textContent.includes('Washer 9')";
    tab.must(refused, "not said beside Meter").await;
    let meters = options(&tab, "fit-meter").await;
    let left = meters.as_array().unwrap();
    assert_eq!(left.len(), 1, "{meters}");
    assert!(left[0].as_str().unwrap().contains(" 73 W"), "{meters}");
    tab.escape().await;
    tab.must("document.querySelector('[role=listbox]') === null", "open")
        .await;
    tab.click(&button(OVERLAY, SAVE)).await;
    fitted(&tab, "Dryer 2").await;
    chrome.close().await;
}

/// Counts what is said of a machine that goes from one part of the page to another: changes inside
/// a live region that was there before.
const LISTEN: &str = "(() => {
    window.__said = [];
    const live = [...document.querySelectorAll('[aria-live]')];
    new MutationObserver(all => {
        const changed = new Set(all.flatMap(c => live.filter(l => l.isConnected && l.contains(c.target))));
        changed.forEach(l => window.__said.push(l.textContent));
    }).observe(document.body, { subtree: true, childList: true, characterData: true });
})()";

#[laravel::test(app = browser_common::create)]
async fn f019_as4_10_a_machine_goes_to_its_row_and_back_without_a_reload(app: Application) {
    let test = "f019_as4_10_a_machine_goes_to_its_row_and_back_without_a_reload";
    let Some(chrome) = chrome(test).await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = open_status(&chrome, &server, &f).await;
    let counts = "document.querySelector('main [data-part=header]').textContent";
    let row = q(&format!("{LOOK} > ul > li #meter-{}", f.device));
    let said =
        |what: &str| format!("window.__said.filter(s => s === 'Washer 1: {what}').length === 1");
    tab.must(format!("{counts}.endsWith('1 ready')"), "not ready")
        .await;
    tab.js(LISTEN).await;

    f.meter
        .set(|p| p.behaviour = Behaviour::Fail(DriverError::Unreachable("unplugged".into())));
    let gone = tab.wait_for(format!("{row} !== null"), GAP_WITHIN).await;
    assert!(gone.is_some(), "no row within the threshold and 3 s");
    tab.must(
        format!("{counts}.endsWith('1 needs a look')"),
        "not counted",
    )
    .await;
    tab.must(said("Offline"), "not said once").await;

    f.meter.set(|p| p.behaviour = Behaviour::Ok);
    let back = format!(
        "{} === null && {counts}.endsWith('1 ready') && {}?.tagName === 'ARTICLE'",
        q(LOOK),
        card(&f)
    );
    let took = tab.wait_for(back, GAP_WITHIN).await;
    assert!(took.is_some(), "still in its row");
    tab.must(said("Idle"), "not said once").await;
    let all = tab.js("window.__said.filter(Boolean)").await;
    assert_eq!(all, json!(["Washer 1: Offline", "Washer 1: Idle"]));
    assert_eq!(tab.js("window.__same_page").await, 1, "the page reloaded");
    chrome.close().await;
}

/// Everything written on the page that stands over a drawn part of a picture, or over other words.
/// What moves in a picture is cut off at the window it moves in, which is drawn itself.
const COVERED: &str = "(() => {
    const words = [];
    const texts = document.createTreeWalker(document.querySelector('main'), NodeFilter.SHOW_TEXT);
    while (texts.nextNode()) {
        const node = texts.currentNode, range = document.createRange();
        const cut = node.parentElement.closest('.sr-only');
        if (cut || !node.textContent.trim()) continue;
        range.selectNodeContents(node);
        const box = node.parentElement.closest('.truncate')?.getBoundingClientRect();
        for (const r of range.getClientRects()) {
            const right = box ? Math.min(r.right, box.right) : r.right;
            words.push({ node, text: node.textContent, left: r.left, right, top: r.top, bottom: r.bottom });
        }
    }
    const drawn = [...document.querySelectorAll('main [data-picture] svg *')]
        .filter(e => e.matches('path, rect, circle, ellipse, line') && !e.closest('defs, [data-moves]'));
    const over = (e, w) => {
        const at = e.getScreenCTM().inverse();
        for (let x = w.left; x <= w.right; x += 3) {
            for (let y = w.top + 3; y <= w.bottom - 3; y += 3) {
                const p = new DOMPoint(x, y).matrixTransform(at);
                if (e.isPointInFill(p) || e.isPointInStroke(p)) return true;
            }
        }
        return false;
    };
    const found = [];
    words.forEach((w, i) => {
        if (drawn.some(e => over(e, w))) found.push(w.text + ' over a picture');
        words.slice(i + 1).filter(o => o.node !== w.node
            && Math.min(w.right, o.right) - Math.max(w.left, o.left) > 1
            && Math.min(w.bottom, o.bottom) - Math.max(w.top, o.top) > 5)
            .forEach(o => found.push(w.text + ' over ' + o.text));
    });
    return found;
})()";

/// Status with the longest it can say: every note on a running and on a finished cycle, a cut cycle
/// in each row, and long names.
async fn longest_status(t: &Api) -> Fixture {
    let f = seed(t).await;
    let started = t.now();
    let mut runs = Vec::new();
    for i in 2..=4 {
        let name = format!("Washer {i} by the window at the back");
        let machine = t.create_machine(f.shop, &name).await;
        let (ip, mac) = (format!("192.168.1.10{i}"), format!("AA:BB:CC:DD:EF:0{i}"));
        let meter = a_meter(t, &f, &ip, &mac, Some(machine)).await;
        start_run(t, (f.shop, machine, meter), started).await;
        runs.push((meter, machine));
    }
    for flag in ["spans_gap", "boundary_uncertain"] {
        exec(&format!("UPDATE cycles SET {flag} = 1")).await;
    }
    let closing = CycleClosing {
        ended_ms: t.now(),
        reason: Some(IncompleteReason::StartInGap),
        energy_wh: 300.0,
        peak_w: 2000.0,
    };
    Cycle::close(runs[1].1, started, closing).await.unwrap();
    for (meter, machine) in runs {
        t.recorder
            .live()
            .cycle(channel_at(meter, 1).await, machine, started)
            .await;
    }
    let refused = t.lan.meter_at("192.168.1.104").expect("the last meter");
    refused.set(|p| p.password = "changed".into());
    t.create_machine(f.shop, "Dryer 12 beside the folding table")
        .await;
    a_meter(t, &f, SECOND_IP, SECOND_MAC, None).await;
    f
}

async fn nothing_is_covered(app: Application, test: &str, sizes: &[(i64, i64)]) {
    let Some(chrome) = chrome(test).await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = longest_status(&t).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = open_status(&chrome, &server, &f).await;
    let shown = format!(
        "document.querySelectorAll('[data-note]').length === 5 && document.querySelectorAll('{LOOK} > ul > li').length === 2"
    );
    let all = tab.wait_for(&shown, GAP_WITHIN).await;
    assert!(all.is_some(), "not everything is on the page");

    for &(width, height) in sizes {
        tab.resize(width, height).await;
        tab.still().await;
        tab.fits("Status", width).await;
        assert_eq!(tab.js(COVERED).await, json!([]), "at {width} px");
        assert_eq!(tab.small_targets().await, json!([]), "at {width} px");
    }
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f019_as4_9_the_notes_on_a_cycle_wrap_and_cover_nothing_on_a_phone(app: Application) {
    let test = "f019_as4_9_the_notes_on_a_cycle_wrap_and_cover_nothing_on_a_phone";
    nothing_is_covered(app, test, &[PHONE]).await;
}

#[laravel::test(app = browser_common::create)]
async fn f019_sc010_nothing_on_status_covers_text_at_any_width(app: Application) {
    let test = "f019_sc010_nothing_on_status_covers_text_at_any_width";
    nothing_is_covered(app, test, &[PHONE, TABLET, DESKTOP]).await;
}

#[laravel::test(app = browser_common::create)]
async fn f019_sc009_a_meter_is_on_a_machine_after_two_presses_or_four(app: Application) {
    let test = "f019_sc009_a_meter_is_on_a_machine_after_two_presses_or_four";
    let Some(chrome) = chrome(test).await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let m = a_morning(&t).await;
    a_meter(&t, &m.f, THIRD_IP, THIRD_MAC, None).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = open_status(&chrome, &server, &m.f).await;
    let presses = "window.__presses";
    let count = "window.__presses = 0;
        window.addEventListener('pointerdown', () => { window.__presses += 1; }, true)";
    tab.js(count).await;

    tab.open_form(&button(LOOK, ADD), FIT).await;
    tab.click(&button(OVERLAY, SAVE)).await;
    fitted(&tab, "Dryer 2").await;
    assert_eq!(tab.js(presses).await, 2, "the machine offered first");

    tab.js("window.__presses = 0").await;
    tab.open_form(&button(UNASSIGNED, "Choose machine"), FIT)
        .await;
    tab.choose("fit-machine", "Washer 1").await;
    tab.click(&button(OVERLAY, SAVE)).await;
    fitted(&tab, "Washer 1").await;
    assert_eq!(tab.js(presses).await, 4, "another machine");
    chrome.close().await;
}
