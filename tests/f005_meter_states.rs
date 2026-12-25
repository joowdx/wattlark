//! A meter's state is derived once (constitution VII): the Meters page and the status board agree,
//! also for a meter on an inactive machine, which only the Meters page lists.

use app::support::fake::channel_of;
use std::collections::HashSet;

use app::models::{Event, EventKind, Fitting, GapCause, Machine, Meter, Shop, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

/// A meter fitted to a machine, with an open gap and no poller yet.
async fn gapped_meter(shop: &Shop, active: bool, now: i64) -> Meter {
    let machine = Machine::factory()
        .recycle(shop)
        .state(move |m, _| m.active(active))
        .create()
        .await
        .unwrap();
    let meter = Meter::factory()
        .with_channels(1)
        .recycle(shop)
        .create()
        .await
        .unwrap();
    create!(Fitting {
        shop_id: shop.id,
        machine_id: machine.id,
        channel_id: channel_of(meter.id, 1),
        from_ms: now - 60_000,
    })
    .await
    .unwrap();
    create!(Event {
        shop_id: shop.id,
        meter_id: Some(meter.id),
        machine_id: Some(machine.id),
        kind: EventKind::Gap,
        cause: Some(GapCause::MeterUnreachable),
        started_ms: now - 5_000,
        ended_ms: None,
        detail: String::new(),
        actor_user_id: None,
    })
    .await
    .unwrap();
    meter
}

#[laravel::test]
async fn meter_with_open_gap_and_no_poller_shows_gap_on_meters_and_status_pages(app: Application) {
    let now = laravel::now().timestamp().as_millisecond();
    let owner = User::factory().create().await.unwrap();
    let shop = Shop::factory().create().await.unwrap();
    let on_board = gapped_meter(&shop, true, now).await;
    let off_board = gapped_meter(&shop, false, now).await;

    app.get(format!("/shops/{}/status", shop.id))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("machines", 1)
        .equals("machines.0.meter.id", on_board.id)
        .equals("machines.0.meter.state", "gap");

    let meters = app
        .get(format!("/shops/{}/meters", shop.id))
        .acting_as(&owner)
        .await;
    let page = meters.assert_inertia();
    let devices = page.prop("meters").and_then(Value::as_array).unwrap();
    let states: HashSet<(String, &str)> = devices
        .iter()
        .map(|d| {
            (
                d["id"].as_str().unwrap().to_owned(),
                d["state"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        states,
        HashSet::from([
            (on_board.id.to_string(), "gap"),
            (off_board.id.to_string(), "gap")
        ])
    );
}
