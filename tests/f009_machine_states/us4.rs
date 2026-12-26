//! US4: a server outage is said once for the shop; the cards say No reading.
use app::models::{Event, EventKind, GapCause, ServerRun};
use app::support::fake::channel_of;
use laravel::time::Timestamp;

use super::*;

/// A second machine, "Dryer 1", with its own meter.
async fn dryer(f: &Fixture) -> Meter {
    let machine = Machine::factory()
        .recycle(&f.shop)
        .state(|m, _| m.name("Dryer 1"))
        .create()
        .await
        .unwrap();
    let meter = Meter::factory()
        .with_channels(1)
        .recycle(&f.shop)
        .create()
        .await
        .unwrap();
    create!(Fitting {
        shop_id: f.shop.id,
        machine_id: machine.id,
        channel_id: channel_of(meter.id, 1),
        from_ms: f.now - 120 * MIN,
    })
    .await
    .unwrap();
    meter
}

async fn gap(f: &Fixture, meter: Uuid, cause: GapCause, started_ms: i64, ended_ms: Option<i64>) {
    create!(Event {
        shop_id: f.shop.id,
        meter_id: Some(meter),
        machine_id: None,
        kind: EventKind::Gap,
        cause: Some(cause),
        started_ms,
        ended_ms,
        detail: String::new(),
        actor_user_id: None,
    })
    .await
    .unwrap();
}

/// Both meters as their pollers publish them during a server-side gap.
async fn server_side(app: &Application, f: &Fixture, dryer: Uuid, cause: GapCause) {
    for (meter, since) in [(f.meter.id, f.now - 10 * MIN), (dryer, f.now - 9 * MIN)] {
        gap(f, meter, cause, since, None).await;
        let live = ChannelLive {
            meter,
            gap_cause: Some(cause),
            ..f.live(PollState::Gap, since)
        };
        publish(app, meter, live).await;
    }
}

async fn banners(app: &Application, f: &Fixture) -> Vec<Value> {
    let page = open(app, &f.owner, &format!("/shops/{}/status", f.shop.id)).await;
    let all = page.prop("banners").unwrap().as_array().unwrap().clone();
    all.into_iter()
        .filter(|b| b["kind"] == "server_network")
        .collect()
}

/// The shop's clock time, with the day when it is not today (contract: Banner `server_network`).
fn shop_time(f: &Fixture, ms: i64) -> String {
    let zone = &f.shop.time_zone;
    let at = Timestamp::from_millisecond(ms)
        .unwrap()
        .in_tz(zone)
        .unwrap();
    let today = Timestamp::from_millisecond(f.now)
        .unwrap()
        .in_tz(zone)
        .unwrap();
    let time = at.strftime("%-I:%M %p").to_string();
    if at.date() == today.date() {
        time
    } else {
        format!("{}, {time}", at.strftime("%b %-d"))
    }
}

#[laravel::test]
async fn f009_as4_1_a_lost_network_is_named_once_with_its_time(app: Application) {
    let f = fixture(&app).await;
    let dryer = dryer(&f).await;
    server_side(&app, &f, dryer.id, GapCause::ServerOffline).await;

    let notices = banners(&app, &f).await;
    let at = shop_time(&f, f.now - 10 * MIN);
    assert_eq!(
        notices[0]["text"],
        format!(
            "The server lost its network at {at}; no machine can be read. Check the server's cable or Wi-Fi."
        )
    );
    assert!(notices[0].get("href").is_none(), "{notices:?}");
}

#[laravel::test]
async fn f009_sc005_a_server_outage_is_one_notice_and_no_card_says_offline(app: Application) {
    let f = fixture(&app).await;
    let dryer = dryer(&f).await;
    server_side(&app, &f, dryer.id, GapCause::ServerOffline).await;

    assert_eq!(banners(&app, &f).await.len(), 1);
    for name in ["Washer 1", "Dryer 1"] {
        assert_eq!(status_of(&app, &f, name).await["code"], "no_reading");
    }
}

#[laravel::test]
async fn f009_as4_2_an_unreachable_router_names_the_router_and_the_cable(app: Application) {
    let f = fixture(&app).await;
    let dryer = dryer(&f).await;
    server_side(&app, &f, dryer.id, GapCause::RouterUnreachable).await;

    let notices = banners(&app, &f).await;
    let at = shop_time(&f, f.now - 10 * MIN);
    assert_eq!(
        notices[0]["text"],
        format!(
            "The server cannot reach the router since {at}; no machine can be read. Check the router and the server's cable."
        )
    );
}

#[laravel::test]
async fn f009_as4_3_once_the_network_is_back_the_notice_goes(app: Application) {
    let f = fixture(&app).await;
    gap(
        &f,
        f.meter.id,
        GapCause::ServerOffline,
        f.now - 10 * MIN,
        Some(f.now - MIN),
    )
    .await;
    publish(&app, f.meter.id, f.live(PollState::Recording, f.now - MIN)).await;

    assert!(banners(&app, &f).await.is_empty());
    assert_eq!(status_of(&app, &f, "Washer 1").await["code"], "idle");
}

#[laravel::test]
async fn f009_as4_4_after_a_restart_a_meter_not_yet_read_is_connecting(app: Application) {
    let f = fixture(&app).await;
    let run = f.now - 2 * MIN;
    gap(
        &f,
        f.meter.id,
        GapCause::ServerStopped,
        f.now - 30 * MIN,
        Some(run),
    )
    .await;
    ServerRun::start(run).await.unwrap();
    let live = ChannelLive {
        last_reading: Some(f.reading(f.now - 30 * MIN)),
        ..f.live(PollState::Recording, f.now - 60 * MIN)
    };
    publish(&app, f.meter.id, live).await;

    let s = status_of(&app, &f, "Washer 1").await;
    assert_eq!(
        s,
        serde_json::json!({ "code": "connecting", "since_ms": run })
    );
    assert!(banners(&app, &f).await.is_empty());
}
