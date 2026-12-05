//! Stored fixtures for the journal tests: a machine on a shipped profile and its readings.

use app::models::{ApplianceProfile, Machine, MachineKind, Plug, Reading, Shop};
use app::services::cycles::Sample;
use laravel::model::create;

pub struct Metered {
    pub shop: Shop,
    pub plug: Plug,
    pub machine: Machine,
}

/// A shop with one plug and a machine on version 1 of the shipped profile `key`.
pub async fn metered(kind: MachineKind, key: &str) -> Metered {
    let shop = Shop::factory().create().await.unwrap();
    let plug = Plug::factory().recycle(&shop).create().await.unwrap();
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
        plug,
        machine,
    }
}

impl Metered {
    pub async fn record(&self, samples: &[Sample]) {
        for s in samples {
            let r = Reading {
                device_id: self.plug.id,
                ts_ms: s.ts_ms,
                shop_id: self.shop.id,
                machine_id: Some(self.machine.id),
                power_w: s.power_w,
                voltage_v: None,
                current_a: None,
                relay_on: true,
            };
            r.record().await.unwrap();
        }
    }
}
