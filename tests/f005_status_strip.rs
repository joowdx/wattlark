//! The status page opens with each meter's last minute of stored readings, so its strip is full at
//! once instead of filling one bar a second.

use app::support::fake::channel_of;
use std::sync::Arc;

use app::models::{Fitting, Machine, Meter, Reading, Shop, User};
use app::services::Clock;
use app::support::fake::ManualClock;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn read(shop: &Shop, meter: &Meter, machine: Option<&Machine>, ts_ms: i64, power_w: f64) {
    Reading {
        channel_id: channel_of(meter.id, 1),
        ts_ms,
        shop_id: shop.id,
        machine_id: machine.map(|m| m.id),
        power_w,
        voltage_v: None,
        current_a: None,
        relay_on: Some(true),
    }
    .record()
    .await
    .unwrap();
}

#[laravel::test]
async fn status_page_opens_with_the_last_minute_of_readings_per_meter(app: Application) {
    let now = 1_796_000_000_000;
    app.swap_as(Arc::new(ManualClock::new(now)) as Arc<dyn Clock>);
    let owner = User::factory().create().await.unwrap();
    let shop = Shop::factory().create().await.unwrap();
    let machine = Machine::factory().recycle(&shop).create().await.unwrap();
    let fitted = Meter::factory()
        .with_channels(1)
        .recycle(&shop)
        .create()
        .await
        .unwrap();
    let spare = Meter::factory()
        .with_channels(1)
        .recycle(&shop)
        .create()
        .await
        .unwrap();
    create!(Fitting {
        shop_id: shop.id,
        machine_id: machine.id,
        channel_id: channel_of(fitted.id, 1),
        from_ms: now - 3_600_000,
    })
    .await
    .unwrap();
    read(&shop, &fitted, Some(&machine), now - 90_000, 999.0).await;
    read(&shop, &fitted, Some(&machine), now - 60_000, 10.0).await;
    read(&shop, &fitted, Some(&machine), now - 30_000, 100.0).await;
    read(&shop, &fitted, Some(&machine), now - 29_400, 110.0).await;
    read(&shop, &fitted, Some(&machine), now - 1, 200.0).await;
    read(&shop, &spare, None, now - 2_000, 5.0).await;

    let res = app
        .get(format!("/shops/{}/status", shop.id))
        .acting_as(&owner)
        .await;
    let page = res.assert_inertia();
    let strip = page.prop("machines.0.meter.strip").unwrap().clone();
    let mut want = vec![Value::Null; 60];
    want[0] = json!(10.0);
    want[30] = json!(110.0);
    want[59] = json!(200.0);
    assert_eq!(strip, json!(want));

    let spare_strip = page.prop("unassigned.0.strip").unwrap();
    assert_eq!(spare_strip[58], json!(5.0));
    assert_eq!(spare_strip.as_array().unwrap().len(), 60);
}
