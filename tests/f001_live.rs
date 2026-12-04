//! The shop live stream (compat.md §9). The stream never ends, so the events it sends are checked
//! on the resource and the HTTP side only on the refusals answered before streaming.

use std::collections::HashMap;

use app::http::resources::LiveEvent;
use app::models::{GapCause, Reading, Shop, User};
use app::services::{LiveKind, LiveMsg, PlugLive, PollState};
use laravel::testing::prelude::*;

const SHOP: i64 = 1;
const OTHER: i64 = 2;

fn live(shop: i64, state: PollState, reading: Option<Reading>) -> PlugLive {
    PlugLive {
        shop,
        machine: Some(9),
        state,
        gap_cause: (state == PollState::Gap).then_some(GapCause::PlugUnreachable),
        since_ms: 1_000,
        ip: None,
        last_reading: reading,
        tick_mono: 0,
    }
}

fn reading(plug: i64) -> Reading {
    Reading {
        device_id: plug,
        ts_ms: 2_000,
        shop_id: SHOP,
        machine_id: Some(9),
        power_w: 512.5,
        voltage_v: Some(230.1),
        current_a: Some(2.2),
        relay_on: true,
    }
}

fn wire(event: &LiveEvent) -> (&'static str, String) {
    match event {
        LiveEvent::State(body) => ("state", serde_json::to_string(body).unwrap()),
        LiveEvent::Reading(body) => ("reading", serde_json::to_string(body).unwrap()),
    }
}

#[test]
fn the_stream_opens_with_each_plug_of_the_shop_by_id_state_then_reading() {
    let snapshot = HashMap::from([
        (5, live(SHOP, PollState::Gap, None)),
        (2, live(SHOP, PollState::Recording, Some(reading(2)))),
        (3, live(OTHER, PollState::Recording, Some(reading(3)))),
    ]);
    let events: Vec<_> = LiveEvent::opening(SHOP, snapshot)
        .iter()
        .map(wire)
        .collect();
    assert_eq!(
        events,
        vec![
            (
                "state",
                r#"{"device_id":2,"gap_cause":null,"machine_id":9,"since_ms":1000,"state":"recording"}"#.into()
            ),
            (
                "reading",
                r#"{"current_a":2.2,"device_id":2,"machine_id":9,"power_w":512.5,"relay_on":true,"ts_ms":2000,"voltage_v":230.1}"#.into()
            ),
            (
                "state",
                r#"{"device_id":5,"gap_cause":"plug_unreachable","machine_id":9,"since_ms":1000,"state":"gap"}"#.into()
            ),
        ]
    );
}

#[test]
fn changes_of_other_shops_are_not_sent() {
    let msg = LiveMsg {
        kind: LiveKind::State,
        plug: 3,
        live: live(OTHER, PollState::Disabled, None),
    };
    assert!(LiveEvent::change(SHOP, &msg).is_none());
}

#[test]
fn a_disabled_plug_sends_its_state() {
    let msg = LiveMsg {
        kind: LiveKind::State,
        plug: 4,
        live: live(SHOP, PollState::Disabled, None),
    };
    let event = LiveEvent::change(SHOP, &msg).expect("an event");
    let (name, body) = wire(&event);
    assert_eq!(name, "state");
    assert!(body.contains(r#""state":"disabled""#));
}

#[laravel::test]
async fn the_stream_is_for_the_owner_only(app: Application) {
    let shop = Shop::factory().create().await.unwrap();
    app.get(format!("/api/shops/{}/live", shop.id))
        .await
        .assert_status(401);
}

#[laravel::test]
async fn an_unknown_shop_has_no_stream(app: Application) {
    let user = User::factory().create().await.unwrap();
    app.get("/api/shops/999/live")
        .acting_as(&user)
        .await
        .assert_status(404);
}
