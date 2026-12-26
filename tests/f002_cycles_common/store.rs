//! Stored fixtures for the journal tests: a machine on a shipped profile and its readings.

use app::models::{ApplianceProfile, Machine, MachineKind, Meter, Reading, Shop};
use app::services::cycles::Sample;
use app::support::fake::channel_of;
use laravel::model::create;

pub struct Metered {
    pub shop: Shop,
    pub meter: Meter,
    pub machine: Machine,
}

/// A shop with one meter and a machine on version 1 of the shipped profile `key`.
pub async fn metered(kind: MachineKind, key: &str) -> Metered {
    let shop = Shop::factory().create().await.unwrap();
    let meter = Meter::factory()
        .with_channels(1)
        .recycle(&shop)
        .create()
        .await
        .unwrap();
    let machine = create!(Machine {
        shop_id: shop.id,
        name: "M1",
        kind,
        profile_id: ApplianceProfile::shipped_id(key, 1),
    })
    .await
    .unwrap();
    Metered {
        shop,
        meter,
        machine,
    }
}

impl Metered {
    pub async fn record(&self, samples: &[Sample]) {
        for s in samples {
            let r = Reading {
                channel_id: channel_of(self.meter.id, 1),
                ts_ms: s.ts_ms,
                shop_id: self.shop.id,
                machine_id: Some(self.machine.id),
                power_w: s.power_w,
                voltage_v: None,
                current_a: None,
                relay_on: Some(true),
            };
            r.record().await.unwrap();
        }
    }
}
