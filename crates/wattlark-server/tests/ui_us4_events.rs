//! 005 User Story 4: the events list, filtered and paged, in the shop's time zone.

mod common;
mod ui_common;

use std::collections::HashSet;

use axum::http::StatusCode;
use chrono::Days;
use ui_common::UiApp;
use wattlark_core::{DeviceId, MachineId, ShopId};
use wattlark_server::store::events::{NewEvent, insert};
use wattlark_server::ui::time::{fmt_in_zone, local_date, local_midnight_ms, zone};

const ZONE: &str = "Asia/Manila";

struct Ev {
    machine: Option<i64>,
    device: Option<i64>,
    kind: &'static str,
    cause: Option<&'static str>,
    started_ms: i64,
    ended_ms: Option<i64>,
}

async fn add(u: &UiApp, shop: i64, e: Ev) -> i64 {
    let mut tx = u.store().begin().await.unwrap();
    let id = insert(
        &mut tx,
        &NewEvent {
            shop_id: ShopId(shop),
            device_id: e.device.map(DeviceId),
            machine_id: e.machine.map(MachineId),
            kind: e.kind,
            cause: e.cause,
            started_ms: e.started_ms,
            ended_ms: e.ended_ms,
            detail: format!("test {}", e.kind),
            actor_user_id: None,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    id.0
}

/// A gap of the plug `device` while it was on `machine`.
fn gap(
    device: i64,
    machine: i64,
    cause: &'static str,
    started_ms: i64,
    ended_ms: Option<i64>,
) -> Ev {
    Ev {
        machine: Some(machine),
        device: Some(device),
        kind: "gap",
        cause: Some(cause),
        started_ms,
        ended_ms,
    }
}

/// The ids of the listed events, top to bottom.
fn listed(p: &ui_common::Page) -> Vec<i64> {
    p.attrs("table.events tbody tr", "data-event")
        .iter()
        .map(|s| s.parse().unwrap())
        .collect()
}

#[tokio::test]
async fn as4_1_newest_first_with_duration_in_shop_zone() {
    let mut u = UiApp::signed_in().await;
    let f = u.register_plug().await;
    let now = u.now();
    let closed = add(
        &u,
        f.shop,
        gap(
            f.device,
            f.machine,
            "plug_unreachable",
            now - 600_000,
            Some(now - 480_000),
        ),
    )
    .await;
    let open = add(
        &u,
        f.shop,
        Ev {
            machine: Some(f.machine),
            device: Some(f.device),
            kind: "relay_off",
            cause: None,
            started_ms: now - 60_000,
            ended_ms: None,
        },
    )
    .await;

    let p = u.get(&format!("/shops/{}/events", f.shop)).await;
    assert_eq!(p.status, StatusCode::OK, "{}", p.text);
    let ids = listed(&p);
    let (a, b) = (
        ids.iter().position(|&i| i == open).expect("open listed"),
        ids.iter()
            .position(|&i| i == closed)
            .expect("closed listed"),
    );
    assert!(a < b, "newest first: {ids:?}");

    let tz = zone(ZONE);
    let r = format!("tr[data-event='{closed}']");
    assert_eq!(
        p.text_of(&format!("{r} .kind")).as_deref(),
        Some("Not recording")
    );
    assert_eq!(
        p.text_of(&format!("{r} .cause")).as_deref(),
        Some("Plug not answering on the network")
    );
    assert_eq!(
        p.text_of(&format!("{r} .machine")).as_deref(),
        Some("Washer 1")
    );
    assert_eq!(
        p.text_of(&format!("{r} .start")),
        Some(fmt_in_zone(now - 600_000, tz))
    );
    assert_eq!(
        p.text_of(&format!("{r} .end")),
        Some(fmt_in_zone(now - 480_000, tz))
    );
    assert_eq!(
        p.text_of(&format!("{r} .duration")).as_deref(),
        Some("2 min 0 s")
    );

    let r = format!("tr[data-event='{open}']");
    assert_eq!(
        p.text_of(&format!("{r} .kind")).as_deref(),
        Some("Relay switched off")
    );
    assert_eq!(p.text_of(&format!("{r} .end")).as_deref(), Some("ongoing"));
    // An ongoing event's duration runs to now.
    assert_eq!(
        p.text_of(&format!("{r} .duration")).as_deref(),
        Some("1 min 0 s")
    );
}

#[tokio::test]
async fn as4_2_filters_round_trip_in_url() {
    let mut u = UiApp::signed_in().await;
    let f = u.register_plug().await;
    let dryer = u.create_machine(f.shop, "Dryer 1").await;
    let tz = zone(ZONE);
    let day = local_date(u.now(), tz).unwrap();
    let at = local_midnight_ms(day, tz) + 3_600_000;
    let earlier = local_midnight_ms(day.checked_sub_days(Days::new(3)).unwrap(), tz) + 3_600_000;

    let want = add(
        &u,
        f.shop,
        gap(
            f.device,
            f.machine,
            "plug_unreachable",
            at,
            Some(at + 30_000),
        ),
    )
    .await;
    let other_cause = add(
        &u,
        f.shop,
        gap(
            f.device,
            f.machine,
            "auth_failed",
            at + 60_000,
            Some(at + 90_000),
        ),
    )
    .await;
    let other_machine = add(
        &u,
        f.shop,
        gap(f.device, dryer, "plug_unreachable", at, Some(at + 30_000)),
    )
    .await;
    let other_day = add(
        &u,
        f.shop,
        gap(
            f.device,
            f.machine,
            "plug_unreachable",
            earlier,
            Some(earlier + 30_000),
        ),
    )
    .await;

    let p = u.get(&format!("/shops/{}/events", f.shop)).await;
    let all: HashSet<i64> = listed(&p).into_iter().collect();
    for id in [want, other_cause, other_machine, other_day] {
        assert!(all.contains(&id), "{id} unfiltered");
    }

    let d = day.format("%Y-%m-%d").to_string();
    let path = format!(
        "/shops/{}/events?machine_id={}&kind=gap&cause=plug_unreachable&from={d}&to={d}",
        f.shop, f.machine
    );
    let p = u.get(&path).await;
    assert_eq!(p.status, StatusCode::OK, "{}", p.text);
    assert_eq!(listed(&p), vec![want]);

    // The filter form shows what the address says, so a reload or bookmark keeps the view.
    let form = "form.filter";
    assert_eq!(p.attr(form, "method").as_deref(), Some("get"));
    assert_eq!(
        p.attr(
            &format!("{form} select[name=machine_id] option[selected]"),
            "value"
        ),
        Some(f.machine.to_string())
    );
    assert_eq!(
        p.attr(
            &format!("{form} select[name=kind] option[selected]"),
            "value"
        )
        .as_deref(),
        Some("gap")
    );
    assert_eq!(
        p.attr(
            &format!("{form} select[name=cause] option[selected]"),
            "value"
        )
        .as_deref(),
        Some("plug_unreachable")
    );
    assert_eq!(
        p.attr(&format!("{form} input[name=from]"), "value"),
        Some(d.clone())
    );
    assert_eq!(p.attr(&format!("{form} input[name=to]"), "value"), Some(d));

    // Nothing matches: the page says so.
    let p = u
        .get(&format!(
            "/shops/{}/events?machine_id={dryer}&cause=auth_failed",
            f.shop
        ))
        .await;
    assert!(listed(&p).is_empty());
    assert!(
        p.main_text().contains("No events match"),
        "{}",
        p.main_text()
    );
}

#[tokio::test]
async fn as4_3_older_page_no_duplicates_or_skips() {
    let mut u = UiApp::signed_in().await;
    let f = u.register_plug().await;
    let base = u.now() - 10_000_000;
    let mut made = HashSet::new();
    for i in 0..150_i64 {
        // Pairs share a start time, so paging must break ties by id.
        let t = base + (i / 2) * 1000;
        let id = add(
            &u,
            f.shop,
            Ev {
                machine: Some(f.machine),
                device: Some(f.device),
                kind: "relay_off",
                cause: None,
                started_ms: t,
                ended_ms: Some(t + 500),
            },
        )
        .await;
        made.insert(id);
    }

    let mut path = format!("/shops/{}/events?kind=relay_off", f.shop);
    let mut seen = Vec::new();
    let mut pages = 0;
    loop {
        let p = u.get(&path).await;
        assert_eq!(p.status, StatusCode::OK, "{}", p.text);
        let ids = listed(&p);
        seen.extend(ids.iter().copied());
        pages += 1;
        match p.attr("a.older", "href") {
            Some(href) => {
                assert_eq!(ids.len(), 100);
                assert!(href.contains("kind=relay_off"), "{href}");
                assert!(
                    href.contains(&format!("before_id={}", ids.last().unwrap())),
                    "{href}"
                );
                path = href.replace("&amp;", "&");
            }
            None => break,
        }
        assert!(pages < 5, "paging does not end");
    }
    assert_eq!(pages, 2);
    assert_eq!(seen.len(), 150, "no duplicates");
    assert_eq!(
        seen.iter().copied().collect::<HashSet<_>>(),
        made,
        "no skips"
    );
}

#[tokio::test]
async fn from_after_to_refused() {
    let mut u = UiApp::signed_in().await;
    let shop = u.create_shop("Main").await;

    let p = u
        .get(&format!(
            "/shops/{shop}/events?from=2026-11-20&to=2026-11-10"
        ))
        .await;
    assert_eq!(p.status, StatusCode::BAD_REQUEST, "{}", p.text);
    let e = p.field_error("to").expect("error beside the end date");
    assert!(e.contains("on or after"), "{e}");
    // The refused values stay in the form.
    assert_eq!(
        p.attr("form.filter input[name=from]", "value").as_deref(),
        Some("2026-11-20")
    );

    let p = u
        .get(&format!("/shops/{shop}/events?from=2026-13-01"))
        .await;
    assert_eq!(p.status, StatusCode::BAD_REQUEST, "{}", p.text);
    assert!(p.field_error("from").is_some());
}
