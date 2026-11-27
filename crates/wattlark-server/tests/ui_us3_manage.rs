//! 005 User Story 3: managing machines, plugs, accounts and shop settings.

mod common;
mod ui_common;

use std::sync::atomic::Ordering;

use axum::http::StatusCode;
use common::{PLUG_MAC, TAPO_LOGIN};
use ui_common::UiApp;
use wattlark_server::ui::time::{fmt_in_zone, zone};

/// The last `n` audit entries, newest first, as `entity/action`.
async fn last_audit(u: &UiApp, n: i64) -> Vec<String> {
    sqlx::query_scalar::<_, String>(
        "SELECT entity || '/' || action FROM audit_log ORDER BY seq DESC LIMIT ?",
    )
    .bind(n)
    .fetch_all(u.store().reader())
    .await
    .unwrap()
}

async fn audit_count(u: &UiApp) -> i64 {
    u.scalar("SELECT count(*) FROM audit_log").await
}

#[tokio::test]
async fn as3_1_rename_deactivate_and_reactivate_machine() {
    let mut u = UiApp::signed_in().await;
    let f = u.register_plug().await;
    u.run_secs(2).await;
    let shop = f.shop.to_string();
    let path = format!("/machines/{}", f.machine);
    let row = format!("tr#machine-{}", f.machine);

    let list = u.get(&format!("/shops/{}/machines", f.shop)).await;
    let form = format!("{row} form[action='{path}']");
    assert_eq!(
        list.attr(&format!("{form} input[name=name]"), "value")
            .as_deref(),
        Some("Washer 1")
    );
    assert!(list.has(&format!("{form} select[name=active]")));

    let p = u
        .post_follow(
            &path,
            &[("shop", &shop), ("name", "Washer A"), ("active", "1")],
        )
        .await;
    assert_eq!(p.status, StatusCode::OK, "{}", p.text);
    assert!(p.text_of(&row).unwrap().contains("Washer A"));
    let status = u.get(&format!("/shops/{}/status", f.shop)).await;
    let th = format!("tr[data-machine='{}'] th", f.machine);
    assert!(status.text_of(&th).unwrap().contains("Washer A"));

    // Marked not in use: greyed in the list, gone from the status screen.
    let p = u
        .post_follow(
            &path,
            &[("shop", &shop), ("name", "Washer A"), ("active", "0")],
        )
        .await;
    assert_eq!(p.attr(&row, "class").as_deref(), Some("inactive"));
    assert!(p.text_of(&format!("{row} .in-use")).unwrap().contains("No"));
    let status = u.get(&format!("/shops/{}/status", f.shop)).await;
    assert!(!status.has(&th), "{}", status.text);

    let p = u
        .post_follow(
            &path,
            &[("shop", &shop), ("name", "Washer A"), ("active", "1")],
        )
        .await;
    assert_ne!(p.attr(&row, "class").as_deref(), Some("inactive"));
    let status = u.get(&format!("/shops/{}/status", f.shop)).await;
    assert!(status.has(&th));
    assert_eq!(
        last_audit(&u, 3).await,
        ["machine/update", "machine/update", "machine/update"]
    );
}

#[tokio::test]
async fn as3_2_move_plug_with_confirm_two_audit_entries() {
    let mut u = UiApp::signed_in().await;
    let f = u.register_plug().await;
    let b = u.create_machine(f.shop, "Washer 2").await;
    let shop = f.shop.to_string();
    let device = f.device.to_string();

    // Machine B's plug picker names the machine holding each plug, for the confirm step.
    let list = u.get(&format!("/shops/{}/machines", f.shop)).await;
    let form = format!("tr#machine-{b} form.assign");
    assert_eq!(
        list.attr(&form, "action"),
        Some(format!("/machines/{b}/plug"))
    );
    assert_eq!(
        list.attr(&form, "data-machine-name").as_deref(),
        Some("Washer 2")
    );
    let opt = format!("{form} option[value='{device}']");
    assert!(list.text_of(&opt).unwrap().contains(PLUG_MAC));
    assert_eq!(list.attr(&opt, "data-holder").as_deref(), Some("Washer 1"));
    assert_eq!(
        list.attr(&opt, "data-holder-id"),
        Some(f.machine.to_string())
    );
    assert_eq!(
        list.attr(&format!("{form} input[name=move]"), "value")
            .as_deref(),
        Some("0")
    );

    // Confirmed in the browser: `move=1`.
    let before = audit_count(&u).await;
    let p = u
        .post_follow(
            &format!("/machines/{b}/plug"),
            &[("shop", &shop), ("device_id", &device), ("move", "1")],
        )
        .await;
    assert_eq!(p.status, StatusCode::OK, "{}", p.text);
    assert!(
        p.text_of(&format!("tr#machine-{b} .plug"))
            .unwrap()
            .contains(PLUG_MAC)
    );
    assert!(
        p.text_of(&format!("tr#machine-{} .plug", f.machine))
            .unwrap()
            .contains("No plug")
    );
    assert_eq!(audit_count(&u).await, before + 2);
    assert_eq!(
        last_audit(&u, 2).await,
        ["assignment/assign", "assignment/unassign"]
    );
}

#[tokio::test]
async fn as3_3_assign_held_plug_without_move_names_holder() {
    let mut u = UiApp::signed_in().await;
    let f = u.register_plug().await;
    let b = u.create_machine(f.shop, "Washer 2").await;
    let before = audit_count(&u).await;

    // A stale page or no script: no `move`, so the API refuses and the page says who holds it.
    let p = u
        .post_form(
            &format!("/machines/{b}/plug"),
            &[
                ("shop", &f.shop.to_string()),
                ("device_id", &f.device.to_string()),
                ("move", "0"),
            ],
        )
        .await;
    assert_eq!(p.status, StatusCode::CONFLICT, "{}", p.text);
    let alert = p
        .text_of(&format!("tr#machine-{b} [role=alert]"))
        .expect("alert in the row");
    assert!(alert.contains("Washer 1"), "{alert}");
    assert!(
        p.text_of(&format!("tr#machine-{} .plug", f.machine))
            .unwrap()
            .contains(PLUG_MAC)
    );
    assert_eq!(audit_count(&u).await, before);

    // Unassigning a plug: the empty choice.
    let p = u
        .post_follow(
            &format!("/machines/{}/plug", f.machine),
            &[
                ("shop", &f.shop.to_string()),
                ("device_id", ""),
                ("move", "0"),
            ],
        )
        .await;
    assert!(
        p.text_of(&format!("tr#machine-{} .plug", f.machine))
            .unwrap()
            .contains("No plug")
    );
}

#[tokio::test]
async fn as3_4_disable_plug_shows_disabled_not_fault() {
    let mut u = UiApp::signed_in().await;
    let f = u.register_plug().await;
    u.run_secs(2).await;
    let row = format!("tr#plug-{}", f.device);

    let plugs = u.get(&format!("/shops/{}/plugs", f.shop)).await;
    let button = format!("{row} form[action='/plugs/{}/disable'] button", f.device);
    let ask = plugs.attr(&button, "data-confirm").expect("confirm step");
    assert!(ask.contains(PLUG_MAC) && ask.contains("Washer 1"), "{ask}");

    let p = u
        .post_follow(&format!("/plugs/{}/disable", f.device), &[])
        .await;
    assert_eq!(p.status, StatusCode::OK, "{}", p.text);
    assert!(p.text_of(&row).unwrap().contains("Disabled"));
    assert!(p.has(&format!("{row} form[action='/plugs/{}/enable']", f.device)));

    // It stops recording, and the status screen says disabled, not a fault.
    u.run_secs(1).await;
    let last = u.last_reading_ms(f.device).await;
    u.run_secs(15).await;
    assert_eq!(u.last_reading_ms(f.device).await, last);
    let status = u.get(&format!("/shops/{}/status", f.shop)).await;
    let r = format!("tr[data-device='{}']", f.device);
    assert_eq!(status.attr(&r, "data-state").as_deref(), Some("disabled"));
    assert_eq!(
        status.text_of(&format!("{r} .badge")).as_deref(),
        Some("Disabled")
    );
    assert_eq!(status.text_of(&format!("{r} .cause")).as_deref(), Some(""));
    assert!(!status.has(&format!("{r} a.scan-ip")));

    let p = u
        .post_follow(&format!("/plugs/{}/enable", f.device), &[])
        .await;
    assert!(p.text_of(&row).unwrap().contains("Enabled"));
    u.run_secs(3).await;
    assert!(u.last_reading_ms(f.device).await > last);
    assert_eq!(last_audit(&u, 2).await, ["device/enable", "device/disable"]);
}

#[tokio::test]
async fn as3_5_reenter_password_updates_status_and_time() {
    let mut u = UiApp::signed_in().await;
    let f = u.register_plug().await;
    u.run_secs(2).await;
    let new_password = "changed-in-the-app-9";
    f.plug.set(|s| s.password = new_password.into());
    u.run_secs(15).await;
    let row = format!("tr#account-{}", f.account);
    let p = u.get(&format!("/shops/{}/accounts", f.shop)).await;
    assert!(p.text_of(&row).unwrap().contains("Password needs re-entry"));
    let stalled = u.last_reading_ms(f.device).await;

    let p = u
        .post_follow(
            &format!("/accounts/{}/password", f.account),
            &[("password", new_password)],
        )
        .await;
    assert_eq!(p.status, StatusCode::OK, "{}", p.text);
    let set = fmt_in_zone(u.now(), zone("Asia/Manila"));
    assert_eq!(
        p.text_of(&format!("{row} td[data-label='Password set']"))
            .as_deref(),
        Some(set.as_str())
    );
    assert!(!p.text.contains(new_password));

    // The status follows the plugs' verdict: OK once they accept it, and they resume recording.
    u.run_secs(65).await;
    assert!(u.last_reading_ms(f.device).await > stalled);
    let p = u.get(&format!("/shops/{}/accounts", f.shop)).await;
    let text = p.text_of(&row).unwrap();
    assert!(text.contains(TAPO_LOGIN) && text.contains("OK"), "{text}");
    assert!(!text.contains("re-entry"), "{text}");
}

#[tokio::test]
async fn as3_6_settings_invalid_values_refused_beside_field() {
    let mut u = UiApp::signed_in().await;
    let shop = u.create_shop("Main").await;
    let path = format!("/shops/{shop}/settings");

    let p = u.get(&path).await;
    assert_eq!(p.status, StatusCode::OK, "{}", p.text);
    assert_eq!(
        p.attr("form.settings input[name=name]", "value").as_deref(),
        Some("Main")
    );
    assert_eq!(
        p.attr(
            "form.settings select[name=time_zone] option[selected]",
            "value"
        )
        .as_deref(),
        Some("Asia/Manila")
    );
    assert_eq!(
        p.attr("form.settings input[name=gap_threshold_s]", "value")
            .as_deref(),
        Some("10")
    );

    let p = u
        .post_form(
            &path,
            &[
                ("name", "Main"),
                ("time_zone", "Asia/Manila"),
                ("gap_threshold_s", "2"),
            ],
        )
        .await;
    assert_eq!(p.status, StatusCode::BAD_REQUEST, "{}", p.text);
    assert!(p.field_error("gap_threshold_s").unwrap().contains("5–300"));
    assert_eq!(
        p.attr("form.settings input[name=gap_threshold_s]", "value")
            .as_deref(),
        Some("2")
    );

    let p = u
        .post_form(
            &path,
            &[
                ("name", "Main"),
                ("time_zone", "Mars/Olympus"),
                ("gap_threshold_s", "10"),
            ],
        )
        .await;
    assert_eq!(p.status, StatusCode::BAD_REQUEST, "{}", p.text);
    assert!(p.field_error("time_zone").is_some(), "{}", p.text);

    // Not a number: refused by the page itself.
    let p = u
        .post_form(
            &path,
            &[
                ("name", "Main"),
                ("time_zone", "Asia/Manila"),
                ("gap_threshold_s", "ten"),
            ],
        )
        .await;
    assert_eq!(p.status, StatusCode::BAD_REQUEST, "{}", p.text);
    assert!(p.field_error("gap_threshold_s").is_some());

    let p = u
        .post_follow(
            &path,
            &[
                ("name", "Main Street"),
                ("time_zone", "Europe/Berlin"),
                ("gap_threshold_s", "30"),
            ],
        )
        .await;
    assert_eq!(p.status, StatusCode::OK, "{}", p.text);
    assert_eq!(
        p.attr(
            "form.settings select[name=time_zone] option[selected]",
            "value"
        )
        .as_deref(),
        Some("Europe/Berlin")
    );
    assert_eq!(
        p.attr("form.settings input[name=gap_threshold_s]", "value")
            .as_deref(),
        Some("30")
    );
    assert!(p.text_of("h1").unwrap().contains("Main Street"));
    assert_eq!(last_audit(&u, 1).await, ["shop/update"]);
}

#[tokio::test]
async fn changes_refused_when_history_broken_shows_reason() {
    let mut u = UiApp::signed_in().await;
    let f = u.register_plug().await;
    u.app.state.audit_ok.store(false, Ordering::SeqCst);
    let before = audit_count(&u).await;

    let p = u
        .post_form(
            &format!("/machines/{}", f.machine),
            &[
                ("shop", &f.shop.to_string()),
                ("name", "Renamed"),
                ("active", "1"),
            ],
        )
        .await;
    assert_eq!(p.status, StatusCode::SERVICE_UNAVAILABLE, "{}", p.text);
    let alert = p.alert().expect("alert");
    assert!(
        alert.contains("change history failed verification"),
        "{alert}"
    );

    let p = u
        .post_form(
            &format!("/shops/{}/settings", f.shop),
            &[
                ("name", "Renamed"),
                ("time_zone", "Asia/Manila"),
                ("gap_threshold_s", "10"),
            ],
        )
        .await;
    assert_eq!(p.status, StatusCode::SERVICE_UNAVAILABLE, "{}", p.text);
    assert!(
        p.alert()
            .unwrap()
            .contains("change history failed verification")
    );

    let p = u
        .post_form(&format!("/plugs/{}/disable", f.device), &[])
        .await;
    assert_eq!(p.status, StatusCode::SERVICE_UNAVAILABLE, "{}", p.text);
    assert!(p.main_text().contains("change history failed verification"));
    assert_eq!(audit_count(&u).await, before);
}
