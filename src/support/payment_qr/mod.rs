//! QR Ph payment codes, the national standard that banks and e-wallets share (015 research R1, R2
//! and R8). The only place on the server that knows their format; the app's is `pay/PaymentQr.kt`,
//! and both are tested against `tests/fixtures/payment_qr.json`.

pub mod banks;
mod code;
pub mod drawing;
mod fields;
pub mod picture;

use serde::Serialize;

pub use code::{CodeKind, PaymentCode, account_end};

/// Why a picture or a text is not a payment code that can be used, in the order of the checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CodeRefusal {
    BadPicture,
    Unreadable,
    TwoCodes,
    NotPaymentCode,
    Damaged,
    NotPhilippine,
    UnknownKind,
    NoAccount,
    OnePayment,
}
