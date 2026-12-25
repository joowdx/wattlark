//! A plug's state is derived once (constitution VII): the Plugs page and the status board agree,
//! also for a plug on an inactive machine, which only the Plugs page lists.

use std::collections::HashSet;

use app::models::{Assignment, Event, EventKind, GapCause, Machine, Plug, Shop, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

/// A plug fitted to a machine, with an open gap and no poller yet.
async fn gapped_plug(shop: &Shop, active: bool, now: i64) -> Plug {
    let machine = Machine::factory()
        .recycle(shop)
        .state(move |m, _| m.active(active))
        .create()
        .await
        .unwrap();
    let plug = Plug::factory().recycle(shop).create().await.unwrap();
    create!(Assignment {
        shop_id: shop.id,
        machine_id: machine.id,
        device_id: plug.id,
        from_ms: now - 60_000,
    })
    .await
    .unwrap();
    create!(Event {
        shop_id: shop.id,
        device_id: Some(plug.id),
        machine_id: Some(machine.id),
        kind: EventKind::Gap,
        cause: Some(GapCause::PlugUnreachable),
        started_ms: now - 5_000,
        ended_ms: None,
        detail: String::new(),
        actor_user_id: None,
    })
    .await
    .unwrap();
    plug
}

#[laravel::test]
async fn plug_with_open_gap_and_no_poller_shows_gap_on_plugs_and_status_pages(app: Application) {
    let now = laravel::now().timestamp().as_millisecond();
    let owner = User::factory().create().await.unwrap();
    let shop = Shop::factory().create().await.unwrap();
    let on_board = gapped_plug(&shop, true, now).await;
    let off_board = gapped_plug(&shop, false, now).await;

    app.get(format!("/shops/{}/status", shop.id))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("machines", 1)
        .equals("machines.0.device.id", on_board.id)
        .equals("machines.0.device.state", "gap");

    let plugs = app
        .get(format!("/shops/{}/plugs", shop.id))
        .acting_as(&owner)
        .await;
    let page = plugs.assert_inertia();
    let devices = page.prop("devices").and_then(Value::as_array).unwrap();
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
