//! 009: a machine's last ended cycle, for Finished.
use app::models::{Cycle, CycleClosing, Machine, Meter, Shop, Witness};
use app::support::fake::channel_of;
use laravel::testing::prelude::*;

async fn witness() -> Witness {
    let shop = Shop::factory().create().await.unwrap();
    let machine = Machine::factory().recycle(&shop).create().await.unwrap();
    let meter = Meter::factory()
        .with_channels(1)
        .recycle(&shop)
        .create()
        .await
        .unwrap();
    Witness {
        shop_id: shop.id,
        machine_id: machine.id,
        channel_id: channel_of(meter.id, 1),
        profile_id: machine.profile_id,
        profile_validated: true,
    }
}

async fn ended(w: Witness, started_ms: i64, ended_ms: i64) {
    Cycle::open(w, started_ms).await.unwrap();
    let closing = CycleClosing {
        ended_ms,
        reason: None,
        energy_wh: 1.0,
        peak_w: 1.0,
    };
    Cycle::close(w.machine_id, started_ms, closing)
        .await
        .unwrap();
}

#[laravel::test]
async fn none_without_an_ended_cycle(_app: Application) {
    let w = witness().await;
    assert!(
        Cycle::last_ended_of_machine(w.machine_id)
            .await
            .unwrap()
            .is_none()
    );
    Cycle::open(w, 1_000).await.unwrap();
    assert!(
        Cycle::last_ended_of_machine(w.machine_id)
            .await
            .unwrap()
            .is_none()
    );
}

#[laravel::test]
async fn the_latest_ended_cycle_not_the_open_one(_app: Application) {
    let w = witness().await;
    ended(w, 1_000, 5_000).await;
    ended(w, 10_000, 20_000).await;
    Cycle::open(w, 30_000).await.unwrap();
    let last = Cycle::last_ended_of_machine(w.machine_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!((last.started_ms, last.ended_ms), (10_000, Some(20_000)));
}
