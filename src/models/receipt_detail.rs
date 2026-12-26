use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::models::{LaterPayment, Sale};

/// What the receipt says about the payment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReceiptState {
    Complete,
    Processing,
    Failed,
}

/// What was read from the photo of a payment's receipt (026 research R6). Written with the payment,
/// never changed.
#[model]
pub struct ReceiptDetail {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub sale_id: Uuid,
    /// The `LaterPayment` it was read for; None for the sale itself.
    pub payment_id: Option<Uuid>,
    pub reference: Option<String>,
    pub instapay: Option<String>,
    /// The last six digits of `instapay`: apps show a different number of them.
    pub instapay_key: Option<String>,
    /// `YYYY-MM-DD`, as printed.
    pub read_day: Option<String>,
    /// `HH:MM`, as printed.
    pub read_time: Option<String>,
    /// The account it was paid to, with `*` for each hidden digit.
    pub account: Option<String>,
    pub account_name: Option<String>,
    pub fee_minor: Option<i64>,
    pub state: Option<ReceiptState>,
    /// Whether `account` is the shop's; None when it cannot be said.
    pub account_fits: Option<bool>,
    /// Whether the date is that of the payment; None when it cannot be said.
    pub date_fits: Option<bool>,

    #[belongs_to]
    pub sale: BelongsTo<Sale>,
    #[belongs_to]
    pub payment: BelongsTo<Option<LaterPayment>>,
}
