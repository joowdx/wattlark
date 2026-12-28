//! Owner screens (Inertia) at the top level; the 001 JSON API in `api`.

pub mod api;

pub mod account_passwords;
pub mod attendant_passwords;
pub mod attendants;
pub mod audit_verifications;
pub mod catalogue_items;
pub mod code_trials;
pub mod counters;
pub mod held_decisions;
pub mod held_records;
pub mod home;
pub mod item_sales;
pub mod item_variants;
pub mod kind_orders;
pub mod later_payments;
pub mod machine_channels;
pub mod machine_readings;
pub mod machine_reconciliations;
pub mod machines;
pub mod meter_channels;
pub mod meter_enablements;
pub mod meter_networks;
pub mod meter_passwords;
pub mod meter_scans;
pub mod meters;
pub mod no_shift_sales;
pub mod order_additions;
pub mod order_names;
pub mod order_photos;
pub mod order_steps;
pub mod orders;
pub mod payment_code_readings;
pub mod payment_method_codes;
pub mod payment_methods;
pub mod payment_photos;
pub mod payment_undo_decisions;
pub mod payment_undo_requests;
pub mod payments_taken;
pub mod phone_enrolments;
pub mod phones;
pub mod queue_orders;
pub mod queues;
pub mod receipt_photos;
pub mod received_payments;
pub mod reconciliations;
pub mod released_orders;
pub mod sales;
pub mod service_photos;
pub mod sessions;
pub mod setup;
pub mod shift_closings;
pub mod shift_reconciliations;
pub mod shifts;
pub mod shop_events;
pub mod shop_icons;
pub mod shop_live_feeds;
pub mod shop_queues;
pub mod shop_statuses;
pub mod shops;
pub mod small_photos;
pub mod smaller_photos;
pub mod stock;
pub mod stock_entries;
pub mod stock_entry_reversals;
pub mod system;
pub mod unpaid_orders;
pub mod void_decisions;
pub mod void_requests;

use laravel::http::{IntoResponse, Response};
use laravel::storage::Bytes;

/// A photo, never kept by the browser: it shows what customers own and what they paid.
fn jpeg(picture: Bytes) -> Response {
    picture
        .with_header("content-type", "image/jpeg")
        .with_header("cache-control", "no-store")
        .into_response()
}
