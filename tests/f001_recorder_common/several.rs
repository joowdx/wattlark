//! Meters of any model, already in a shop with a machine on each of the first channels: what the
//! 022 tests of the recorder start from.

use app::models::{Fitting, Machine, Meter, Shop};
use app::services::Secret;
use app::support::fake::{FakeMeter, MeterState, channel_of};
use laravel::model::create;
use laravel::str::Uuid;

use super::Rig;

/// The own password of the simulated meters here.
pub const OWN_PASSWORD: &str = "fake-own-password-1";

pub struct Several {
    pub shop: Shop,
    /// The machine of channel 1, 2, …
    pub machines: Vec<Uuid>,
    pub device: Uuid,
    pub meter: FakeMeter,
}

impl Several {
    /// The channel with this number.
    pub fn channel(&self, number: i64) -> Uuid {
        channel_of(self.device, number)
    }
}

impl Rig {
    /// A running meter of `model` with its own password, and a machine on each channel.
    pub async fn several(&self, model: &str, mac: &str, ip: &str) -> Several {
        let shop = self.shop().await;
        let state = MeterState::of(model, mac, OWN_PASSWORD);
        let mut machines = Vec::new();
        for _ in 0..state.channels.len() {
            machines.push(self.machine(&shop).await);
        }
        self.install(shop, state, ip, machines).await
    }

    /// Puts `state` at `ip`, stores it as a meter of `shop` with these machines, and records it.
    pub async fn install(
        &self,
        shop: Shop,
        state: MeterState,
        ip: &str,
        machines: Vec<Uuid>,
    ) -> Several {
        let id = laravel::str::uuid7();
        let has_one = !state.password.is_empty();
        let sealed = self.secrets.seal(id, &Secret::new(state.password.clone()));
        let now = self.now();
        let stored = Meter::factory()
            .with_channels(i64::try_from(state.channels.len()).unwrap())
            .recycle(&shop)
            .create()
            .id(id)
            .mac(state.mac.to_string())
            .model(&state.model)
            .account_id(None::<Uuid>)
            .password_ct(has_one.then_some(sealed.ciphertext))
            .password_nonce(has_one.then(|| sealed.nonce.to_vec()))
            .password_set_ms(has_one.then_some(now))
            .last_ip(ip)
            .await
            .unwrap();
        for (number, machine) in (1..).zip(&machines) {
            create!(Fitting {
                shop_id: shop.id,
                machine_id: *machine,
                channel_id: channel_of(stored.id, number),
                from_ms: now,
            })
            .await
            .unwrap();
        }
        let meter = self.lan.add(ip, state);
        self.recorder.reload(stored.id).await.unwrap();
        Several {
            shop,
            machines,
            device: stored.id,
            meter,
        }
    }

    /// A machine that is watched for the cycles of this profile.
    pub async fn machine_with(&self, shop: &Shop, profile: Uuid) -> Uuid {
        let machine = Machine::factory().recycle(shop).create();
        machine.profile_id(profile).await.unwrap().id
    }
}
