//! 005 User Story 1 (part 2): scanning for plugs and registering them in the browser.

mod common;
mod ui_common;

use axum::http::{Method, StatusCode};
use common::{PLUG_IP, PLUG_MAC, TAPO_LOGIN, TAPO_PASSWORD};
use ui_common::{Page, UiApp, form_encode, send_raw};
use wattlark_drivers::fake::FAKE_DRIVER;

struct Shop {
    id: i64,
    account: i64,
    machine: i64,
}

async fn shop_with_account(u: &UiApp, password: &str) -> Shop {
    let id = u.create_shop("Main").await;
    let account = u.create_account(id, TAPO_LOGIN, password).await;
    let machine = u.create_machine(id, "Washer 1").await;
    Shop {
        id,
        account,
        machine,
    }
}

async fn scan(u: &mut UiApp, s: &Shop, target: &str) -> Page {
    u.post_form(
        &format!("/shops/{}/scan", s.id),
        &[("account_id", &s.account.to_string()), ("target", target)],
    )
    .await
}

fn found_macs(p: &Page) -> Vec<String> {
    p.attrs("table.found tbody tr", "data-mac")
}

#[tokio::test]
async fn as1_6_scan_whole_network_lists_found_plugs() {
    let mut u = UiApp::signed_in().await;
    let s = shop_with_account(&u, TAPO_PASSWORD).await;
    u.add_plug(PLUG_IP, PLUG_MAC);
    u.add_plug("192.168.1.51", "AA:BB:CC:DD:EE:02");

    let plugs = u.get(&format!("/shops/{}/plugs", s.id)).await;
    assert_eq!(plugs.status, StatusCode::OK);
    assert!(plugs.has("form#scan select[name=account_id]"));
    assert!(plugs.has("form#scan input[name=target]"));
    // The submit button names its busy text (the progress indicator, FR-022).
    assert!(plugs.attr("form#scan button", "data-busy").is_some());

    let p = scan(&mut u, &s, "").await;
    assert_eq!(p.status, StatusCode::OK, "{}", p.text);
    let macs = found_macs(&p);
    assert_eq!(macs, vec![PLUG_MAC.to_string(), "AA:BB:CC:DD:EE:02".into()]);
    let row = p.text_of("table.found tbody tr").unwrap();
    assert!(
        row.contains(PLUG_IP) && row.contains("Not registered"),
        "{row}"
    );
    assert!(row.contains(wattlark_drivers::fake::FAKE_MODEL), "{row}");
}

#[tokio::test]
async fn as1_7_scan_one_ip_finds_plug_on_other_subnet() {
    let mut u = UiApp::signed_in().await;
    let s = shop_with_account(&u, TAPO_PASSWORD).await;
    u.add_plug("192.168.5.20", PLUG_MAC);
    u.lan.beyond_broadcast("192.168.5.20");

    let p = scan(&mut u, &s, "").await;
    assert!(found_macs(&p).is_empty());
    let p = scan(&mut u, &s, " 192.168.5.20 ").await;
    assert_eq!(p.status, StatusCode::OK, "{}", p.text);
    assert_eq!(found_macs(&p), vec![PLUG_MAC.to_string()]);
    assert_eq!(
        p.attr("table.found form input[name=ip]", "value")
            .as_deref(),
        Some("192.168.5.20")
    );
}

#[tokio::test]
async fn as1_8_register_found_plug_then_status_shows_reading() {
    let mut u = UiApp::signed_in().await;
    let s = shop_with_account(&u, TAPO_PASSWORD).await;
    u.add_plug(PLUG_IP, PLUG_MAC);
    let found = scan(&mut u, &s, "").await;
    let form = "table.found form";
    assert_eq!(
        found.attr(form, "action"),
        Some(format!("/shops/{}/plugs", s.id))
    );
    let hidden = |name: &str| {
        found
            .attr(&format!("{form} input[name={name}]"), "value")
            .unwrap_or_else(|| panic!("hidden {name}"))
    };
    assert_eq!(hidden("mac"), PLUG_MAC);
    assert_eq!(hidden("driver"), FAKE_DRIVER);
    let machines = found.attrs(&format!("{form} select[name=machine_id] option"), "value");
    assert!(machines.contains(&String::new()), "a 'no machine' choice");
    assert!(machines.contains(&s.machine.to_string()));

    let p = u
        .post_form(
            &format!("/shops/{}/plugs", s.id),
            &[
                ("mac", &hidden("mac")),
                ("ip", &hidden("ip")),
                ("driver", &hidden("driver")),
                ("account_id", &hidden("account_id")),
                ("machine_id", &s.machine.to_string()),
            ],
        )
        .await;
    assert_eq!(p.status, StatusCode::SEE_OTHER, "{}", p.text);
    let to = p.location().unwrap().to_string();
    let (path, frag) = to.split_once('#').expect("fragment");
    assert_eq!(path, format!("/shops/{}/status", s.id));
    let device = frag
        .strip_prefix("device-")
        .unwrap()
        .parse::<i64>()
        .unwrap();

    u.run_secs(5).await;
    let status = u.get(path).await;
    let row = format!("[data-device='{device}']");
    assert!(status.has(&format!("#device-{device}")), "{}", status.text);
    let power = status.text_of(&format!("{row} .power")).unwrap();
    assert_eq!(power, "2.0 W");
    assert!(
        status
            .text_of(&format!("{row} .state"))
            .unwrap()
            .contains("Recording")
    );

    // The plugs page lists it as registered, on its machine.
    let plugs = u.get(&format!("/shops/{}/plugs", s.id)).await;
    let r = plugs.text_of(&format!("#plug-{device}")).unwrap();
    assert!(r.contains(PLUG_MAC) && r.contains("Washer 1"), "{r}");
    // Scanning again: the plug is registered and has no register button.
    let again = scan(&mut u, &s, "").await;
    let r = again.text_of("table.found tbody tr").unwrap();
    assert!(r.contains("Registered") && r.contains("Washer 1"), "{r}");
    assert!(!again.has("table.found form"));
}

#[tokio::test]
async fn as1_9_refused_password_shows_reenter_form() {
    let mut u = UiApp::signed_in().await;
    let s = shop_with_account(&u, "not-the-plug-password").await;
    u.add_plug(PLUG_IP, PLUG_MAC);
    let p = scan(&mut u, &s, "").await;
    assert_eq!(p.status, StatusCode::UNPROCESSABLE_ENTITY, "{}", p.text);
    assert_eq!(
        p.alert().as_deref(),
        Some("The plugs refused this account's password.")
    );
    let form = format!("form[action='/accounts/{}/password']", s.account);
    assert!(p.has(&format!("{form} input[name=password][type=password]")));
    let back = p
        .attr(&format!("{form} input[name=back]"), "value")
        .unwrap();
    assert_eq!(back, format!("/shops/{}/plugs", s.id));
    assert!(!p.text.contains("not-the-plug-password"));

    // Re-entering it returns to the plugs page, and the next scan finds the plug.
    let r = u
        .post_form(
            &format!("/accounts/{}/password", s.account),
            &[("password", TAPO_PASSWORD), ("back", &back)],
        )
        .await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.text);
    assert_eq!(r.location(), Some(back.as_str()));
    assert_eq!(
        found_macs(&scan(&mut u, &s, "").await),
        vec![PLUG_MAC.to_string()]
    );
}

#[tokio::test]
async fn register_manually_by_mac_and_ip() {
    let mut u = UiApp::signed_in().await;
    let s = shop_with_account(&u, TAPO_PASSWORD).await;
    let plugs = u.get(&format!("/shops/{}/plugs", s.id)).await;
    let drivers = plugs.attrs("form#register select[name=driver] option", "value");
    assert!(drivers.contains(&FAKE_DRIVER.to_string()), "{drivers:?}");

    let path = format!("/shops/{}/plugs", s.id);
    let p = u
        .post_form(
            &path,
            &[
                ("mac", "not-a-mac"),
                ("ip", PLUG_IP),
                ("driver", FAKE_DRIVER),
                ("account_id", &s.account.to_string()),
                ("machine_id", ""),
            ],
        )
        .await;
    assert_eq!(p.status, StatusCode::BAD_REQUEST);
    assert!(p.field_error("mac").is_some(), "{}", p.text);
    assert_eq!(
        p.attr("form#register input[name=mac]", "value").as_deref(),
        Some("not-a-mac")
    );

    let p = u
        .post_form(
            &path,
            &[
                ("mac", "aa:bb:cc:dd:ee:01"),
                ("ip", PLUG_IP),
                ("driver", FAKE_DRIVER),
                ("account_id", &s.account.to_string()),
                ("machine_id", ""),
            ],
        )
        .await;
    assert_eq!(p.status, StatusCode::SEE_OTHER, "{}", p.text);
    let plugs = u.get(&path).await;
    let rows = plugs.texts("table.plugs tbody tr");
    assert_eq!(rows.len(), 1);
    assert!(
        rows[0].contains(PLUG_MAC) && rows[0].contains(PLUG_IP),
        "{rows:?}"
    );
}

#[tokio::test]
async fn invalid_scan_target_is_a_field_error() {
    let mut u = UiApp::signed_in().await;
    let s = shop_with_account(&u, TAPO_PASSWORD).await;
    for bad in ["plug.local", "192.168.1.300", "10.0.0"] {
        let p = scan(&mut u, &s, bad).await;
        assert_eq!(p.status, StatusCode::BAD_REQUEST, "{bad}");
        assert!(p.field_error("target").is_some(), "{bad}: {}", p.text);
        assert_eq!(
            p.attr("form#scan input[name=target]", "value").as_deref(),
            Some(bad)
        );
    }
    assert_eq!(u.lan.scans(), 0, "invalid targets never reach the network");
}

#[tokio::test]
async fn second_concurrent_scan_shows_already_running() {
    let u = UiApp::signed_in().await;
    let s = shop_with_account(&u, TAPO_PASSWORD).await;
    u.add_plug(PLUG_IP, PLUG_MAC);
    u.lan.hold_scans(true);
    let path = format!("/shops/{}/scan", s.id);
    let body = form_encode(&[("account_id", &s.account.to_string()), ("target", "")]);
    let cookie = u.browser.clone();
    let router = u.router.clone();
    let peer = u.peer;
    let first = send_raw(
        &router,
        peer,
        cookie.as_deref(),
        Method::POST,
        &path,
        Some(body.clone()),
        &[],
    );
    let second = async {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while u.lan.scans_held() == 0 && std::time::Instant::now() < deadline {
            tokio::task::yield_now().await;
        }
        let p = send_raw(
            &router,
            peer,
            cookie.as_deref(),
            Method::POST,
            &path,
            Some(body.clone()),
            &[],
        )
        .await;
        u.lan.hold_scans(false);
        p
    };
    let (first, second) = tokio::join!(first, second);
    assert_eq!(first.status, StatusCode::OK);
    assert_eq!(second.status, StatusCode::CONFLICT);
    assert_eq!(
        second.alert().as_deref(),
        Some("A scan is already running for this shop. Wait for it to finish.")
    );
}

#[tokio::test]
async fn scan_nothing_found_suggests_one_ip() {
    let mut u = UiApp::signed_in().await;
    let s = shop_with_account(&u, TAPO_PASSWORD).await;
    let p = scan(&mut u, &s, "").await;
    assert_eq!(p.status, StatusCode::OK);
    assert!(found_macs(&p).is_empty());
    let text = p.main_text();
    assert!(text.contains("No plugs found"), "{text}");
    assert!(text.contains("IP address"), "{text}");
    assert!(
        p.has("form#scan input[name=target]"),
        "scan again from the results"
    );
}
