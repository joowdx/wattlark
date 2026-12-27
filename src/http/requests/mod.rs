//! The inputs a use case takes, shared by its screen and API handlers like Laravel's form
//! requests: each holds the rules and who may send it, so both doors validate alike.

pub mod attendants;
pub mod catalogue;
pub mod contacts;
pub mod days;
pub mod held_records;
pub mod item_packs;
pub mod item_uses;
pub mod item_variants;
pub mod later_payments;
pub mod machine_channels;
pub mod meters;
pub mod order_additions;
pub mod order_photos;
pub mod order_things;
pub mod orders;
pub mod payment_codes;
pub mod payment_methods;
pub mod payments_taken;
pub mod people;
pub mod phones;
pub mod queues;
pub mod receipt_photos;
pub mod received_payments;
pub mod reconciliations;
pub mod records;
pub mod sales;
pub mod service_photos;
pub mod sessions;
pub mod setup;
pub mod shifts;
pub mod shops;
pub mod stock_entries;
pub mod voids;
