//! Bringing an old server's database across whole (spec 007 US3, contracts/cli.md
//! `wattlark:import`, data-model.md Migration run). The source is opened read-only and its audit
//! chain and sealed passwords are checked before anything is written; every table is then copied
//! into this app's database in one transaction, which rolls back unless the copy's chain, counts
//! and checksums match the source's.

mod old_database;
pub mod owner_passwords;
mod report;
mod rows;
mod run;

pub use report::{Chain, Report, TableCheck, last_imported_ms};
pub use run::{Finished, Outcome, Request, run};

/// Why a run refused, with its exit code (contracts/cli.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    LockHeld,
    ChainBroken,
    TargetExists,
    DiskSpace,
    KeyMismatch,
    Mismatch,
}

impl Why {
    pub fn exit_code(self) -> u8 {
        match self {
            Self::LockHeld => 2,
            Self::ChainBroken => 3,
            Self::TargetExists => 4,
            Self::DiskSpace => 5,
            Self::KeyMismatch => 6,
            Self::Mismatch => 7,
        }
    }

    /// The report's `result`.
    pub fn result(self) -> &'static str {
        match self {
            Self::LockHeld => "refused:lock_held",
            Self::ChainBroken => "refused:chain_broken",
            Self::TargetExists => "refused:target_exists",
            Self::DiskSpace => "refused:disk_space",
            Self::KeyMismatch => "refused:key_mismatch",
            Self::Mismatch => "refused:mismatch",
        }
    }
}
