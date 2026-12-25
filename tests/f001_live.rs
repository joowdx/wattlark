//! The shop live stream (compat.md §9). The stream never ends, so the events it sends are checked
//! on the resource and the HTTP side only on the refusals answered before streaming.
use laravel::str::Uuid;

use std::collections::HashMap;

use app::http::resources::LiveEvent;
use app::models::{GapCause, Reading, Shop, User};
use app::services::{ChannelLive, LiveKind, LiveMsg, PollState};
use laravel::testing::prelude::*;

const SHOP: Uuid = id(1);
const OTHER: Uuid = id(2);
const MACHINE: Uuid = id(9);
const METER: Uuid = id(8);

const fn id(n: u8) -> Uuid {
    Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0000 | n as u128)
}

fn live(shop: Uuid, state: PollState, reading: Option<Reading>) -> ChannelLive {
    ChannelLive {
        meter: METER,
        shop,
        account: None,
        machine: Some(MACHINE),
        state,
        gap_cause: (state == PollState::Gap).then_some(GapCause::MeterUnreachable),
        since_ms: 1_000,
        ip: None,
        last_reading: reading,
        tick_mono: 0,
        status: None,
    }
}

fn reading(channel: Uuid) -> Reading {
    Reading {
        channel_id: channel,
        ts_ms: 2_000,
        shop_id: SHOP,
        machine_id: Some(MACHINE),
        power_w: 512.5,
        voltage_v: Some(230.1),
        current_a: Some(2.2),
        relay_on: Some(true),
    }
}

fn wire(event: &LiveEvent) -> (&'static str, String) {
    match event {
        LiveEvent::State(body) => ("state", serde_json::to_string(body).unwrap()),
        LiveEvent::Reading(body) => ("reading", serde_json::to_string(body).unwrap()),
        LiveEvent::Cycle(body) => ("cycle", serde_json::to_string(body).unwrap()),
        LiveEvent::Queue(body) => ("queue", serde_json::to_string(body).unwrap()),
    }
}

#[test]
fn the_stream_opens_with_each_channel_of_the_shop_by_id_state_then_reading() {
    let snapshot = HashMap::from([
        (id(5), live(SHOP, PollState::Gap, None)),
        (
            id(2),
            live(SHOP, PollState::Recording, Some(reading(id(2)))),
        ),
        (
            id(3),
            live(OTHER, PollState::Recording, Some(reading(id(3)))),
        ),
    ]);
    let events: Vec<_> = LiveEvent::opening(SHOP, snapshot)
        .iter()
        .map(wire)
        .collect();
    let (two, five, m, meter) = (id(2), id(5), MACHINE, METER);
    assert_eq!(
        events,
        vec![
            (
                "state",
                format!(
                    r#"{{"channel_id":"{two}","gap_cause":null,"machine_id":"{m}","meter_id":"{meter}","since_ms":1000,"state":"recording"}}"#
                )
            ),
            (
                "reading",
                format!(
                    r#"{{"channel_id":"{two}","current_a":2.2,"machine_id":"{m}","meter_id":"{meter}","power_w":512.5,"relay_on":true,"ts_ms":2000,"voltage_v":230.1}}"#
                )
            ),
            (
                "state",
                format!(
                    r#"{{"channel_id":"{five}","gap_cause":"meter_unreachable","machine_id":"{m}","meter_id":"{meter}","since_ms":1000,"state":"gap"}}"#
                )
            ),
        ]
    );
}

#[test]
fn changes_of_other_shops_are_not_sent() {
    let msg = LiveMsg {
        kind: LiveKind::State,
        channel: id(3),
        live: live(OTHER, PollState::Disabled, None),
    };
    assert!(LiveEvent::change(SHOP, &msg).is_none());
}

#[test]
fn a_disabled_meter_sends_its_state() {
    let msg = LiveMsg {
        kind: LiveKind::State,
        channel: id(4),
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
    app.get(format!("/api/shops/{}/live", Uuid::nil()))
        .acting_as(&user)
        .await
        .assert_status(404);
}

/// 009 contract "Live stream": the `state` event carries the machine's status, and leaves it out
/// for a meter with no machine.
#[test]
fn f009_the_state_event_carries_the_status() {
    use app::actions::machine_statuses::{MachineStatus, StatusCode};
    let mut with = live(SHOP, PollState::Recording, None);
    with.status = Some(MachineStatus {
        code: StatusCode::Idle,
        since_ms: 1_000,
        cause: None,
        cycle: None,
        next: None,
    });
    let (_, body) = wire(&LiveEvent::state(id(3), &with));
    assert!(
        body.ends_with(r#""state":"recording","status":{"code":"idle","since_ms":1000}}"#),
        "{body}"
    );
    let snapshot = HashMap::from([(id(3), with)]);
    let (_, opening) = wire(&LiveEvent::opening(SHOP, snapshot)[0]);
    assert!(opening.contains(r#""status":{"code":"idle""#), "{opening}");

    let without = ChannelLive {
        machine: None,
        ..live(SHOP, PollState::Recording, None)
    };
    let (_, body) = wire(&LiveEvent::state(id(3), &without));
    assert!(!body.contains("status"), "{body}");
}
