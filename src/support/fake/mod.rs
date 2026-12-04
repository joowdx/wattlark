//! Scripted plugs for tests and demos. A [`FakeLan`] holds plugs by IP; tests change a plug's
//! state, move it to another IP or make it fail while the server polls it.

mod clock;
mod driver;
mod free_space;
mod net_diag;
mod scanner;

pub use clock::ManualClock;
pub use driver::{
    Behaviour, FAKE_DRIVER, FAKE_MODEL, FAKE_VENDOR, FakeDriver, FakeLan, FakePlug, PlugState,
};
pub use free_space::FakeFreeSpace;
pub use net_diag::FakeNetDiag;
pub use scanner::FakeScanner;
