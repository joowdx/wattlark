//! What is saved of a meter is what the meter told, and never what was typed.

use app::models::MeterChannel;
use app::support::fake::{FAKE_DRIVER, FAKE_THREE_CHANNELS, FAKE_TWO_CHANNELS};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::f022_adding::adding::{Adding, history_of};
use crate::f022_adding::common::meter_shop::{IP, MAC};
use crate::f022_adding::common::{USERNAME, data};
use crate::f022_adding::{OWN_PASSWORD, body};

#[laravel::test]
async fn f022_as2_4_the_model_and_the_name_are_those_the_meter_told(app: Application) {
    let t = Adding::new(&app).await;
    t.put(FAKE_TWO_CHANNELS, IP, MAC, OWN_PASSWORD)
        .set(|m| m.name = Some(" Dryers\u{0} ".into()));
    t.added(body(
        MAC,
        json!({ "password": OWN_PASSWORD, "model": "typed", "name": "typed" }),
    ))
    .await;

    let meter = t.meter(MAC).await;
    assert_eq!(meter.shop_id, t.k.shop.id);
    assert_eq!(meter.driver, FAKE_DRIVER);
    assert_eq!(meter.model, FAKE_TWO_CHANNELS, "its code");
    assert_eq!(meter.name.as_deref(), Some("Dryers"));
    assert_eq!(meter.last_ip.as_deref(), Some(IP));
    assert!(meter.enabled);
    assert_eq!(meter.created_ms, t.k.now());
}

#[laravel::test]
async fn f022_as2_4_the_channels_are_those_that_were_read(app: Application) {
    let t = Adding::new(&app).await;
    // A model of three with one left out in its app: one silent, one the other way round.
    let clamp = t.put(FAKE_THREE_CHANNELS, IP, MAC, OWN_PASSWORD);
    clamp.set(|m| {
        m.channels.pop();
        m.channels[0].power_w = -412.0;
        m.channels[1].silent = Some("no numbers".into());
    });
    let added = t
        .added(body(MAC, json!({ "password": OWN_PASSWORD })))
        .await;

    let meter = t.meter(MAC).await;
    let channels = MeterChannel::of(meter.id).await.unwrap();
    let stored: Vec<_> = channels.iter().map(|c| (c.number, c.reversed)).collect();
    assert_eq!(stored, [(1, true), (2, false)]);
    assert_eq!(
        added["channels"],
        json!([
            {
                "id": channels[0].id, "number": 1, "machine_id": null, "reversed": true,
                "last_reading": { "ts_ms": t.k.now(), "power_w": 412.0 },
            },
            {
                "id": channels[1].id, "number": 2, "machine_id": null, "reversed": false,
                "last_reading": null,
            },
        ])
    );
}

#[laravel::test]
async fn f022_as2_3_the_answer_has_the_meter_and_the_history_its_making(app: Application) {
    let t = Adding::new(&app).await;
    t.put_plug(IP, MAC);
    let added = t
        .added(body(MAC, json!({ "account_id": t.account.id })))
        .await;
    let meter = t.meter(MAC).await;
    for (field, value) in [
        ("id", json!(meter.id)),
        ("mac", json!(MAC)),
        ("ip", json!(IP)),
        ("maker", json!("Simulated")),
        ("model", json!("P110M")),
    ] {
        assert_eq!(added[field], value, "{field}");
    }
    assert_eq!(added["channels"][0]["last_reading"]["power_w"], 2.0);

    let history = history_of("meter").await;
    assert_eq!(history.len(), 1);
    let made = &history[0];
    assert_eq!((made.action.as_str(), made.entity_id), ("create", meter.id));
    assert_eq!(made.actor_user_id, Some(t.owner.id));
    let told: Value = data(made);
    for (field, value) in [
        ("mac", json!(MAC)),
        ("driver", json!(FAKE_DRIVER)),
        ("model", json!("P110M")),
        ("channels", json!(1)),
        ("ip", json!(IP)),
    ] {
        assert_eq!(told[field], value, "{field}");
    }
    assert!(made.data.contains(USERNAME), "whose login: {told}");
}
