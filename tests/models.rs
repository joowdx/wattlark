//! Models map the store's columns and enums both ways; secrets stay out of JSON; readings are
//! stored once per meter and millisecond.

use app::models::{
    Account, AccountStatus, Event, EventKind, GapCause, Machine, MachineKind, Meter, Reading, Shop,
};
use app::support::fake::channel_of;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn factories_build_a_shop_tree(_app: Application) {
    let shop = Shop::factory().create().await.unwrap();
    let machine = Machine::factory().recycle(&shop).create().await.unwrap();
    let meter = Meter::factory()
        .with_channels(1)
        .recycle(&shop)
        .create()
        .await
        .unwrap();
    let account = Account::find(meter.account_id.unwrap())
        .await
        .unwrap()
        .unwrap();

    assert_eq!(shop.gap_threshold_s, 10);
    assert_eq!(
        (machine.shop_id, machine.kind, machine.active),
        (shop.id, MachineKind::Washer, true)
    );
    assert_eq!((meter.shop_id, account.shop_id), (shop.id, shop.id));
    assert!(meter.enabled);
    assert_eq!(account.status, AccountStatus::Ok);
}

#[laravel::test]
async fn sealed_password_never_serialized(_app: Application) {
    let shop = Shop::factory().create().await.unwrap();
    let account = Account::factory().recycle(&shop).create().await.unwrap();
    let json = serde_json::to_value(&account).unwrap();

    assert!(json.get("password_ct").is_none());
    assert!(json.get("password_nonce").is_none());
    assert_eq!(json["vendor"], "simulated");
}

#[laravel::test]
async fn reading_stored_once_per_millisecond(_app: Application) {
    let shop = Shop::factory().create().await.unwrap();
    let meter = Meter::factory()
        .with_channels(1)
        .recycle(&shop)
        .create()
        .await
        .unwrap();
    let reading = Reading {
        channel_id: channel_of(meter.id, 1),
        ts_ms: 1_000,
        shop_id: shop.id,
        machine_id: None,
        power_w: 512.5,
        voltage_v: Some(229.0),
        current_a: Some(2.2),
        relay_on: Some(true),
    };

    assert!(reading.record().await.unwrap());
    assert!(!reading.record().await.unwrap());
    assert_eq!(
        Reading::latest(channel_of(meter.id, 1)).await.unwrap(),
        Some(reading.clone())
    );
    assert_eq!(
        Reading::between(channel_of(meter.id, 1), 0, 2_000)
            .await
            .unwrap(),
        vec![reading]
    );
}

#[laravel::test]
async fn gap_event_round_trips_its_cause(_app: Application) {
    let shop = Shop::factory().create().await.unwrap();
    let meter = Meter::factory()
        .with_channels(1)
        .recycle(&shop)
        .create()
        .await
        .unwrap();
    let gap = create!(Event {
        shop_id: shop.id,
        meter_id: Some(meter.id),
        machine_id: None,
        kind: EventKind::Gap,
        cause: Some(GapCause::MeterUnreachable),
        started_ms: 5_000,
        ended_ms: None,
        actor_user_id: None,
    })
    .await
    .unwrap();

    let stored = Event::find(gap.id).await.unwrap().unwrap();
    assert_eq!(
        (stored.kind, stored.cause, stored.detail.as_str()),
        (EventKind::Gap, Some(GapCause::MeterUnreachable), "")
    );
}
