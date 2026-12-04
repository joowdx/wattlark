//! The events list (005 AS4-1 to AS4-3).
use laravel::str::Uuid;

use super::*;

async fn add_event(
    f: &Fixture,
    machine: Uuid,
    kind: EventKind,
    cause: Option<GapCause>,
    started: i64,
    ended: Option<i64>,
) -> Uuid {
    create!(Event {
        shop_id: f.shop.id,
        device_id: Some(f.plug.id),
        machine_id: Some(machine),
        kind: kind,
        cause: cause,
        started_ms: started,
        ended_ms: ended,
        detail: format!("test {kind:?}"),
        actor_user_id: None,
    })
    .await
    .unwrap()
    .id
}

fn listed(page: &AssertablePage) -> Vec<Uuid> {
    page.prop("events")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].as_str().unwrap().parse().unwrap())
        .collect()
}

fn event_row(page: &AssertablePage, id: Uuid) -> Value {
    let events = page.prop("events").unwrap().as_array().unwrap();
    events
        .iter()
        .find(|e| e["id"] == json!(id))
        .cloned()
        .expect("listed")
}

/// The shop-local date of an instant, `YYYY-MM-DD`, moved by `days`.
fn local_day(ms: i64, days: i64) -> String {
    let date = Timestamp::from_millisecond(ms)
        .unwrap()
        .in_tz(ZONE)
        .unwrap()
        .date();
    date.checked_add(laravel::time::Span::new().days(days))
        .unwrap()
        .to_string()
}

#[laravel::test]
async fn f005_as4_1_newest_first_with_duration_in_shop_zone(app: Application) {
    let f = fixture(&app).await;
    let (now, m) = (f.now, f.machine.id);
    let closed = add_event(
        &f,
        m,
        EventKind::Gap,
        Some(GapCause::PlugUnreachable),
        now - 600_000,
        Some(now - 480_000),
    )
    .await;
    let open_one = add_event(&f, m, EventKind::RelayOff, None, now - 60_000, None).await;

    let page = open(&app, &f.owner, &format!("/shops/{}/events", f.shop.id)).await;
    page.component("Events").equals("time_zone", ZONE);
    let ids = listed(&page);
    let at = |id| ids.iter().position(|&x| x == id).unwrap();
    assert!(at(open_one) < at(closed));

    let c = event_row(&page, closed);
    assert_eq!(
        (
            &c["kind"],
            &c["cause"],
            &c["place"],
            &c["started_ms"],
            &c["ended_ms"]
        ),
        (
            &json!("gap"),
            &json!("plug_unreachable"),
            &json!("Washer 1"),
            &json!(now - 600_000),
            &json!(now - 480_000)
        )
    );
    page.equals("labels.kinds.gap", "Not recording")
        .equals("labels.kinds.relay_off", "Relay switched off");

    // An ongoing event has no end; its duration runs to the server's now.
    let o = event_row(&page, open_one);
    assert_eq!(o["ended_ms"], Value::Null);
    page.equals("server_now_ms", now);
}

#[laravel::test]
async fn f005_as4_2_filters_round_trip_in_url(app: Application) {
    let f = fixture(&app).await;
    let dryer = Machine::factory()
        .recycle(&f.shop)
        .state(|m, _| m.name("Dryer 1"))
        .create()
        .await
        .unwrap()
        .id;
    let day = local_day(f.now, 0);
    let midnight =
        |d: &str| shop_time::local_midnight_ms(shop_time::date(d).unwrap(), ZONE).unwrap();
    let at = midnight(&day) + 3_600_000;
    let earlier = midnight(&local_day(f.now, -3)) + 3_600_000;
    let (m, gap) = (f.machine.id, EventKind::Gap);
    let unreachable = Some(GapCause::PlugUnreachable);

    let want = add_event(&f, m, gap, unreachable, at, Some(at + 30_000)).await;
    let other_cause = add_event(
        &f,
        m,
        gap,
        Some(GapCause::AuthFailed),
        at + 60_000,
        Some(at + 90_000),
    )
    .await;
    let other_machine = add_event(&f, dryer, gap, unreachable, at, Some(at + 30_000)).await;
    let other_day = add_event(&f, m, gap, unreachable, earlier, Some(earlier + 30_000)).await;

    let base = format!("/shops/{}/events", f.shop.id);
    let all = listed(&open(&app, &f.owner, &base).await);
    for id in [want, other_cause, other_machine, other_day] {
        assert!(all.contains(&id));
    }

    let page = open(
        &app,
        &f.owner,
        &format!("{base}?machine_id={m}&kind=gap&cause=plug_unreachable&from={day}&to={day}"),
    )
    .await;
    assert_eq!(listed(&page), vec![want]);
    // The filter form shows what the address says, so a reload or bookmark keeps the view.
    page.equals(
        "filters",
        json!({ "machine_id": m.to_string(), "kind": "gap", "cause": "plug_unreachable", "from": day, "to": day }),
    )
    .equals("machines.0.name", "Dryer 1")
    .equals("machines.1.name", "Washer 1")
    .has_count("machines", 2);

    // Nothing matches: the page says so.
    let page = open(
        &app,
        &f.owner,
        &format!("{base}?machine_id={dryer}&cause=auth_failed"),
    )
    .await;
    page.has_count("events", 0).equals("fields", json!({}));
}

#[laravel::test]
async fn f005_as4_3_older_page_no_duplicates_or_skips(app: Application) {
    let f = fixture(&app).await;
    let base_ms = f.now - 10_000_000;
    let mut made = Vec::new();
    for i in 0..150 {
        // Pairs share a start time, so paging must break ties by id.
        let t = base_ms + (i / 2) * 1000;
        made.push(
            add_event(
                &f,
                f.machine.id,
                EventKind::RelayOff,
                None,
                t,
                Some(t + 500),
            )
            .await,
        );
    }

    let mut path = format!("/shops/{}/events?kind=relay_off", f.shop.id);
    let mut seen: Vec<Uuid> = Vec::new();
    let mut pages = 0;
    let last = loop {
        let page = open(&app, &f.owner, &path).await;
        let ids = listed(&page);
        seen.extend(&ids);
        pages += 1;
        let older = page
            .prop("older_before_id")
            .unwrap()
            .as_str()
            .map(|s| s.parse::<Uuid>().unwrap());
        let Some(older) = older else { break page };
        assert_eq!(ids.len(), 100);
        assert_eq!(Some(&older), ids.last());
        page.equals("filters.kind", "relay_off");
        // The page's "Older" link keeps the filters and adds `before_id`.
        path = format!(
            "/shops/{}/events?kind=relay_off&before_id={older}",
            f.shop.id
        );
        assert!(pages < 5, "paging does not end");
    };
    assert_eq!(pages, 2);
    last.equals("newest", true);
    seen.sort_unstable();
    made.sort_unstable();
    assert_eq!(seen, made);
}

#[laravel::test]
async fn f005_as4_from_after_to_refused(app: Application) {
    let f = fixture(&app).await;
    let base = format!("/shops/{}/events", f.shop.id);

    let r = app
        .get(format!("{base}?from=2026-11-20&to=2026-11-10"))
        .acting_as(&f.owner)
        .await;
    r.assert_status(400);
    let page = r.assert_inertia();
    page.component("Events")
        .satisfies("fields.to", |to: String| to.contains("on or after"))
        // The refused values stay in the form.
        .equals("filters.from", "2026-11-20")
        .has_count("events", 0);

    let r = app
        .get(format!("{base}?from=2026-13-01"))
        .acting_as(&f.owner)
        .await;
    r.assert_status(400);
    r.assert_inertia().has("fields.from");

    // A refused start is not compared with the end; an open start is no refusal.
    let r = app
        .get(format!("{base}?from=2026-13-01&to=2026-11-10"))
        .acting_as(&f.owner)
        .await;
    r.assert_status(400);
    r.assert_inertia()
        .equals("fields", json!({ "from": "Enter a date as YYYY-MM-DD." }));
    app.get(format!("{base}?to=2026-11-10"))
        .acting_as(&f.owner)
        .await
        .assert_ok();
}

#[laravel::test]
async fn f005_as4_events_of_an_unknown_shop_are_not_found(app: Application) {
    let owner = User::factory().create().await.unwrap();
    app.get("/shops/999999/events")
        .acting_as(&owner)
        .await
        .assert_not_found();
}

#[test]
fn f005_as4_local_midnight_is_the_first_instant_of_the_day_in_the_zone() {
    let ms = |d: &str, zone: &str| {
        shop_time::local_midnight_ms(shop_time::date(d).unwrap(), zone).unwrap()
    };
    let utc = |s: &str| s.parse::<Timestamp>().unwrap().as_millisecond();
    assert_eq!(ms("2026-12-04", "Asia/Manila"), utc("2026-12-03T16:00:00Z"));
    // Chile skips 00:00 to 01:00 on 6 September 2026: the day starts at 01:00 -03.
    assert_eq!(
        ms("2026-09-06", "America/Santiago"),
        utc("2026-09-06T04:00:00Z")
    );
    let day = shop_time::date("2026-12-04");
    assert_eq!(
        shop_time::local_range_ms(day, day, "UTC").unwrap(),
        (
            Some(utc("2026-12-04T00:00:00Z")),
            Some(utc("2026-12-05T00:00:00Z"))
        )
    );
    for bad in ["2026-13-01", "2026-1-01", "20261201", "", "2026-02-30"] {
        assert!(shop_time::date(bad).is_none(), "{bad}");
    }
}
