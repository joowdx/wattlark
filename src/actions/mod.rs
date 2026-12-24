//! Use cases. Each runs in one transaction and appends its audit entry inside it. Handlers for
//! the API and the screens call the same action.

pub mod accounts;
pub mod attendants;
pub mod catalogue_items;
pub mod code_trials;
pub mod contacts;
pub mod enrolments;
pub mod item_pictures;
pub mod logins;
pub mod machine_plugs;
pub mod machine_profiles;
pub mod machine_statuses;
pub mod machines;
mod made;
mod method_versions;
pub mod payment_codes;
pub mod payment_methods;
pub mod phone_records;
pub mod phone_sessions;
pub mod phones;
pub mod plug_enablements;
pub mod plug_registrations;
pub mod plug_scans;
pub mod plug_states;
pub mod plugs;
pub mod reading_series;
pub mod readings;
pub mod receipt_photos;
pub mod reconciliations;
mod refusal;
pub mod sale_payments;
mod sale_pricing;
pub mod sales;
pub mod server_runs;
pub mod setup;
pub mod shift_closings;
pub mod shifts;
pub mod shop_events;
pub mod shops;
pub mod stock;
pub mod storage_warnings;
pub mod void_decisions;
pub mod void_requests;

pub use made::{Accepted, Made, RecordId, is_late};
pub use refusal::Refusal;
