//! The reconciliation and one machine's timeline in a real browser (004 AS4-5, SC-006): they fit a
//! 360 px phone with 44 px targets and no serious axe finding, and load nothing from another host.

mod browser_common;

use app::models::{
    CatalogueItem, Cycle, CycleStatus, ItemKind, LineSpec, Machine, Sale, Shift, Shop, User,
};
use app::services::Clock;
use app::support::fake::channel_of;
use browser_common::*;
use laravel::db;
use laravel::model::create;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::json;

const MINUTE: i64 = 60_000;

/// A closed shift on `shop` with a wash sold and a cycle counted on `machine`, and the three
/// pages that show it: the shift, the days and the machine (by shift and by today).
async fn reconciled(shop: Uuid, machine: Uuid, device: Uuid, now_ms: i64) -> Vec<String> {
    let shop = Shop::find(shop).await.unwrap().unwrap();
    let machine = Machine::find(machine).await.unwrap().unwrap();
    let attendant = User::factory().attendant(shop.id).create().await.unwrap();
    let owner: Uuid = db::query!("SELECT id FROM users WHERE role = 'owner' LIMIT 1")
        .scalar()
        .await
        .unwrap()
        .expect("the owner");
    let wash = CatalogueItem::factory()
        .recycle(&shop)
        .of(ItemKind::Washer)
        .state(|i, _| i.name("Wash"))
        .priced(6_000, owner)
        .create()
        .await
        .unwrap();
    let opened = now_ms - 180 * MINUTE;
    let shift = create!(Shift {
        shop_id: shop.id,
        opened_by: attendant.id,
        opened_ms: opened,
        opened_arrived_ms: opened,
        opened_certain: true,
        float_minor: 0,
    })
    .await
    .unwrap();
    let line = LineSpec {
        item_id: wash.id,
        item_name: wash.name.clone(),
        item_kind: wash.kind,
        quantity: 2,
        unit_price_minor: 6_000,
    };
    let (shop_id, shift_id, by) = (shop.id, shift.id, attendant.id);
    let sale = Sale::factory()
        .state(move |s, _| {
            s.shop_id(shop_id)
                .shift_id(shift_id)
                .recorded_by(by)
                .ts_ms(opened + 10 * MINUTE)
                .arrived_ms(opened + 10 * MINUTE)
        })
        .lines(vec![line])
        .create()
        .await
        .unwrap();
    queue::put_in(&sale, machine.id, sale.ts_ms).await;
    create!(Cycle {
        shop_id: shop.id,
        machine_id: machine.id,
        channel_id: channel_of(device, 1),
        profile_id: machine.profile_id,
        started_ms: opened + 20 * MINUTE,
        ended_ms: Some(opened + 60 * MINUTE),
        status: CycleStatus::Complete,
        incomplete_reason: None,
        spans_gap: false,
        boundary_uncertain: false,
        profile_not_validated: false,
        energy_wh: Some(120.0),
        peak_w: Some(480.0),
        created_ms: opened + 20 * MINUTE,
    })
    .await
    .unwrap();
    let closed = now_ms - 60 * MINUTE;
    db::query!(
        "UPDATE shifts SET closed_ms = {closed}, closed_arrived_ms = {closed},
                closed_certain = 1, closed_by = {by}, counted_minor = 0,
                expected_minor = 0 WHERE id = {shift_id}"
    )
    .update()
    .await
    .unwrap();
    vec![
        format!("/shifts/{shift_id}/reconciliation"),
        format!("/shops/{shop_id}/reconciliations"),
        format!("/machines/{}/reconciliation?shift={shift_id}", machine.id),
        format!("/machines/{}/reconciliation", machine.id),
    ]
}

#[laravel::test(app = browser_common::create)]
async fn f004_as4_5_reconciliation_and_timeline_at_360_px(app: Application) {
    let Some(chrome) = chrome("f004_as4_5_reconciliation_and_timeline_at_360_px").await else {
        return;
    };
    let axe = axe_source();
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let pages = reconciled(f.shop, f.machine, f.device, t.clock.wall_ms()).await;
    let server = serve(&app).await;

    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in("/system").await;
    for path in &pages {
        tab.open(path).await;
        let filled = "document.querySelector('main').innerText.trim().length > 0";
        assert_eq!(tab.js(filled).await, true, "{path} is empty");
        tab.fits(path, PHONE.0).await;
        assert_eq!(
            tab.small_targets().await,
            json!([]),
            "{path}: controls under 44 px on a phone"
        );
        tab.axe_clean(path, &axe).await;
    }
    tab.open(&pages[2]).await;
    let shown = "[...document.querySelectorAll('[data-entry]')].map(e => e.dataset.entry).filter(k => k !== 'stretch')";
    assert_eq!(tab.js(shown).await, json!(["put_in", "put_in", "cycle"]));
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f004_sc006_no_foreign_loads_and_no_csp_violations(app: Application) {
    let Some(chrome) = chrome("f004_sc006_no_foreign_loads_and_no_csp_violations").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let pages = reconciled(f.shop, f.machine, f.device, t.clock.wall_ms()).await;
    let server = serve(&app).await;

    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in("/system").await;
    for path in &pages {
        tab.open(path).await;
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
    }
    assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");
    chrome.close().await;
}
