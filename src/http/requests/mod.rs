//! The inputs a use case takes, shared by its screen and API handlers like Laravel's form
//! requests: each holds the rules and who may send it, so both doors validate alike.

pub mod attendants;
pub mod catalogue;
pub mod days;
pub mod machine_plugs;
pub mod plugs;
pub mod reconciliations;
pub mod sales;
pub mod sessions;
pub mod setup;
pub mod shifts;
pub mod shops;
pub mod voids;
