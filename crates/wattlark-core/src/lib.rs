//! Pure domain rules for wattlark. No I/O: everything here is testable with synthetic time.

pub mod audit;
pub mod ids;
pub mod mac;
pub mod reading;
pub mod secret;
pub mod witness;

pub use ids::{AccountId, DeviceId, EventId, MachineId, ShopId, UserId};
pub use mac::{Mac, MacError};
pub use reading::{Reading, ReadingError};
pub use secret::Secret;
