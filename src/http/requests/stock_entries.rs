//! A stock submission from the owner's browser: several products at once, stored once per
//! `submit_key`. The app sends the same lines as a record (`requests/records.rs`).

use laravel::str::Uuid;

use crate::actions::stock::{NewStock, NewStockLine, Submission};
use crate::models::WriteOffReason;

#[laravel::input]
#[validate(authenticated)]
pub struct StoreStockEntries {
    #[validate(required, min_length(16), max_length(64))]
    pub submit_key: String,
    #[serde(rename = "type")]
    #[validate(required)]
    pub kind: Submission,
    #[validate(required.message("Add at least one product."), max_items(100))]
    pub entries: Vec<StockLineInput>,
}

#[laravel::input]
pub struct StockLineInput {
    #[validate(required.message("Pick a product."))]
    pub item_id: Uuid,
    #[validate(min_value(1).message("Type a whole number of units above zero."), max_value(10_000_000))]
    pub quantity: Option<i64>,
    #[validate(min_value(0).message("Units on the shelf cannot be negative."), max_value(10_000_000))]
    pub counted: Option<i64>,
    pub reason: Option<WriteOffReason>,
    #[validate(max_length(200).message("Keep the note to 200 characters."))]
    pub note: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreStockReversal {
    #[validate(
        required.message("Say why this entry is wrong."),
        max_length(200).message("Keep the note to 200 characters.")
    )]
    pub note: String,
}

impl From<StoreStockEntries> for NewStock {
    fn from(input: StoreStockEntries) -> Self {
        Self {
            submit_key: input.submit_key,
            kind: input.kind,
            lines: input.entries.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<StockLineInput> for NewStockLine {
    fn from(line: StockLineInput) -> Self {
        Self {
            item_id: line.item_id,
            quantity: line.quantity,
            counted: line.counted,
            reason: line.reason,
            note: line.note,
        }
    }
}
