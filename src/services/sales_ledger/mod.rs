//! Rows ⇄ audit entries for the POS tables (003 research R4a). Triggers stop edits through the
//! app; this catches an edit made by someone who dropped a trigger: every stored row must equal
//! the audit entry written with it, and every POS entry must still have its row.
//!
//! The `*_data` builders are the single source of an entry's `data`: actions write them, the check
//! compares them. An entry may carry extra keys (`previous_minor`, `pending`); only these count.

mod additions;
mod check;
mod data;
mod entries;
mod offers;
mod photo_changes;
mod receipts;
mod received;
mod sales;
mod uses;

pub use additions::addition_data;
pub use check::check;
pub use data::{
    method_data, method_end_data, part_set_data, payment_data, payment_undo_decision_data,
    payment_undo_request_data, price_data, shift_close_data, shift_open_data, void_decision_data,
    void_request_data,
};
pub use offers::{add_on_set_data, way_data};
pub use photo_changes::photo_change_data;
pub use receipts::receipt_data;
pub use received::received_data;
pub use sales::sale_data;
pub use uses::{left_out_set_data, use_set_data};
