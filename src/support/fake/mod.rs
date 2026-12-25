//! Scripted meters for tests and demos. A [`FakeLan`] holds meters by IP; tests change a meter's
//! state, move it to another IP or make it fail while the server polls it.

mod clock;
mod driver;
mod free_space;
mod net_diag;
mod scanner;

use laravel::str::Uuid;

pub use clock::ManualClock;
pub use driver::{
    Behaviour, FAKE_DRIVER, FAKE_MODEL, FAKE_VENDOR, FakeDriver, FakeLan, FakeMeter, MeterState,
};
pub use free_space::FakeFreeSpace;
pub use net_diag::FakeNetDiag;
pub use scanner::FakeScanner;

/// The id that `MeterFactory::with_channels` gives channel `number` of `meter`: never the meter's
/// own, so that a mix-up of the two shows.
pub fn channel_of(meter: Uuid, number: i64) -> Uuid {
    Uuid::from_u128(meter.as_u128() ^ ((number as u128) << 32))
}
