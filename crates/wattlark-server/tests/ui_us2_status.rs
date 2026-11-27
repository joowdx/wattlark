//! 005 User Story 2: the status page, server-rendered part (live updates are browser tests).

mod common;
mod ui_common;

use axum::http::StatusCode;
use common::{PLUG_IP, TAPO_LOGIN};
use ui_common::UiApp;
use wattlark_drivers::DriverError;
use wattlark_drivers::fake::Behaviour;
use wattlark_server::ui::time::{fmt_in_zone, zone};

fn row(device: i64) -> String {
    format!("tr[data-device='{device}']")
}

#[tokio::test]
async fn as2_1_status_lists_values_and_ages() {
    let mut u = UiApp::signed_in().await;
    let f = u.register_plug().await;
    u.run_secs(3).await;
    let last = u.last_reading_ms(f.device).await;

    let p = u.get(&format!("/shops/{}/status", f.shop)).await;
    assert_eq!(p.status, StatusCode::OK);
    let r = row(f.device);
    assert_eq!(p.text_of(&format!("{r} .power")).as_deref(), Some("2.0 W"));
    assert_eq!(
        p.text_of(&format!("{r} .voltage")).as_deref(),
        Some("230.0 V")
    );
    assert_eq!(
        p.text_of(&format!("{r} .current")).as_deref(),
        Some("0.01 A")
    );
    assert_eq!(p.text_of(&format!("{r} .relay")).as_deref(), Some("On"));
    assert!(p.text_of(&format!("{r} .age")).unwrap().ends_with("ago"));
    assert_eq!(p.attr(&r, "data-ts"), Some(last.to_string()));
    assert_eq!(p.attr(&r, "data-machine"), Some(f.machine.to_string()));

    // What the live script needs: the feed, the server's time and the shop's gap threshold.
    let live = "#live";
    assert_eq!(
        p.attr(live, "data-live"),
        Some(format!("/api/shops/{}/live", f.shop))
    );
    let now: i64 = p.attr(live, "data-now").unwrap().parse().unwrap();
    assert_eq!(now, u.now());
    assert_eq!(p.attr(live, "data-threshold-ms").as_deref(), Some("10000"));
    // State changes are announced; readings ticking every second are not.
    assert_eq!(
        p.attr(&format!("{live} {r} .state"), "aria-live")
            .as_deref(),
        Some("polite")
    );
    assert!(p.attr(&format!("{r} .power"), "aria-live").is_none());
    assert_eq!(p.attr("#conn", "role").as_deref(), Some("status"));
}

#[tokio::test]
async fn as2_2_gap_shows_cause_in_words_and_start() {
    let mut u = UiApp::signed_in().await;
    let f = u.register_plug().await;
    u.run_secs(3).await;
    f.plug.set(|s| {
        s.behaviour = Behaviour::Fail(DriverError::Unreachable("no answer".into()));
    });
    u.run_secs(15).await;
    let gap = u
        .events_for(f.device)
        .await
        .into_iter()
        .find(|e| e.kind == "gap")
        .expect("a gap");

    let p = u.get(&format!("/shops/{}/status", f.shop)).await;
    let r = row(f.device);
    assert_eq!(p.attr(&r, "data-state").as_deref(), Some("gap"));
    let state = p.text_of(&format!("{r} .state")).unwrap();
    assert!(state.contains("Not recording"), "{state}");
    assert!(
        state.contains("Plug not answering on the network"),
        "{state}"
    );
    let since = fmt_in_zone(gap.started_ms, zone("Asia/Manila"));
    assert!(state.contains(&since), "{state} / {since}");
}

#[tokio::test]
async fn as2_4_unassigned_plugs_grouped() {
    let mut u = UiApp::signed_in().await;
    let shop = u.create_shop("Main").await;
    let account = u
        .create_account(shop, TAPO_LOGIN, common::TAPO_PASSWORD)
        .await;
    u.create_machine(shop, "Washer 1").await;
    u.add_plug(PLUG_IP, common::PLUG_MAC);
    u.scan(shop, account).await;
    let r = u.register(shop, account, common::PLUG_MAC, None).await;
    let device = r.body["id"].as_i64().unwrap();
    u.run_secs(3).await;

    let p = u.get(&format!("/shops/{shop}/status")).await;
    // The machine has no plug; the plug has no machine and sits in its own group.
    assert!(
        !p.has(&format!("table.status {}", row(device))),
        "{}",
        p.text
    );
    let g = format!("table.unassigned {}", row(device));
    let text = p.text_of(&g).expect("unassigned group");
    assert!(
        text.contains(common::PLUG_MAC) && text.contains(PLUG_IP),
        "{text}"
    );
    assert_eq!(p.text_of(&format!("{g} .power")).as_deref(), Some("2.0 W"));
    assert!(p.main_text().contains("Unassigned plugs"));
}

#[tokio::test]
async fn as2_5_needs_password_banner_links_to_reenter() {
    let mut u = UiApp::signed_in().await;
    let f = u.register_plug().await;
    u.run_secs(3).await;
    f.plug.set(|s| s.password = "changed-in-the-app-9".into());
    u.run_secs(15).await;

    let p = u.get(&format!("/shops/{}/status", f.shop)).await;
    let banner = p
        .text_of(".banners .banner.needs-password")
        .expect("banner");
    assert!(banner.contains(TAPO_LOGIN), "{banner}");
    assert_eq!(
        p.attr(".banners .banner.needs-password a", "href"),
        Some(format!("/shops/{}/accounts#account-{}", f.shop, f.account))
    );
    let state = p.text_of(&format!("{} .state", row(f.device))).unwrap();
    assert!(
        state.contains("Plug refused the account password"),
        "{state}"
    );
}

#[tokio::test]
async fn unreachable_plug_suggests_scanning_its_ip() {
    let mut u = UiApp::signed_in().await;
    let f = u.register_plug().await;
    u.run_secs(3).await;
    // On another subnet, the plug got a new address the server cannot find by itself.
    u.lan.move_plug(PLUG_IP, "192.168.5.77");
    u.lan.beyond_broadcast("192.168.5.77");
    u.run_secs(15).await;

    let p = u.get(&format!("/shops/{}/status", f.shop)).await;
    let r = row(f.device);
    let hint = format!("{r} .state a.scan-ip");
    assert_eq!(p.text_of(&hint).as_deref(), Some("Scan its IP"));
    assert_eq!(
        p.attr(&hint, "href"),
        Some(format!("/shops/{}/plugs#scan", f.shop))
    );

    // A recording plug has no such hint.
    let mut v = UiApp::signed_in().await;
    let g = v.register_plug().await;
    v.run_secs(3).await;
    let p = v.get(&format!("/shops/{}/status", g.shop)).await;
    assert!(!p.has(&format!("{} a.scan-ip", row(g.device))));
}

/// SC-008: the status page of a shop with 20 machines, each with a plug, renders in under 2 s.
#[tokio::test]
async fn sc008_status_for_20_machines_under_2s() {
    let mut u = UiApp::signed_in().await;
    let shop = u.create_shop("Main").await;
    let account = u
        .create_account(shop, TAPO_LOGIN, common::TAPO_PASSWORD)
        .await;
    let mut plugs = Vec::new();
    for i in 1..=20 {
        let mac = format!("AA:BB:CC:DD:EE:{i:02X}");
        plugs.push(u.add_plug(&format!("192.168.1.{}", 100 + i), &mac));
        let machine = u.create_machine(shop, &format!("Washer {i}")).await;
        let r = u.scan(shop, account).await;
        assert_eq!(r.status, StatusCode::OK, "{}", r.text);
        let r = u.register(shop, account, &mac, Some(machine)).await;
        assert_eq!(r.status, StatusCode::CREATED, "{}", r.text);
    }
    u.run_secs(3).await;

    let started = std::time::Instant::now();
    let p = u.get(&format!("/shops/{shop}/status")).await;
    let took = started.elapsed();
    assert_eq!(p.status, StatusCode::OK, "{}", p.text);
    assert_eq!(p.attrs("tr[data-device]", "data-device").len(), 20);
    assert!(
        took < std::time::Duration::from_secs(2),
        "status page took {took:?}"
    );
}
