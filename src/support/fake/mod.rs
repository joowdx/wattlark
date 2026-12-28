//! Scripted meters for tests and demos. A [`FakeLan`] holds meters by IP; tests change a meter's
//! state, move it to another IP or make it fail while the server polls it.

pub mod check_meters;
mod clock;
mod driver;
mod finder;
mod free_space;
mod lan;
mod models;
mod net_diag;
mod networks;

use laravel::str::Uuid;

pub use clock::ManualClock;
pub use driver::{FAKE_DRIVER, FAKE_VENDOR, FakeDriver};
pub use finder::FakeFinder;
pub use free_space::FakeFreeSpace;
pub use lan::{Behaviour, ChannelState, FakeLan, FakeMeter, MeterState};
pub use models::{
    FAKE_FOUR_CHANNELS, FAKE_MODEL, FAKE_NO_SIGN_IN, FAKE_OWN_PASSWORD, FAKE_THREE_CHANNELS,
    FAKE_TWO_CHANNELS,
};
pub use net_diag::FakeNetDiag;
pub use networks::FakeNetworks;

/// The id that `MeterFactory::with_channels` gives channel `number` of `meter`: never the meter's
/// own, so that a mix-up of the two shows.
pub fn channel_of(meter: Uuid, number: i64) -> Uuid {
    Uuid::from_u128(meter.as_u128() ^ ((number as u128) << 32))
}
