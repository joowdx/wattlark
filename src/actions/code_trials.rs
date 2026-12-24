//! Trying a payment code with an amount in it (015 US3). Not every bank takes one, so the amount is
//! put in only after the owner scanned a code of ₱1.00 and saw it.

use laravel::str::Uuid;

use super::Refusal;
use super::method_versions::{self, Settings};
use crate::models::{PaymentMethod, PaymentMethodVersion};
use crate::support::{Money, transaction};

/// What the code for the trial asks for.
pub const AMOUNT: Money = Money(100);

/// Whether the amount showed when the owner scanned the code `code_id`.
pub struct Answer {
    pub code_id: Uuid,
    pub worked: bool,
}

pub async fn store(
    actor: Uuid,
    method: &PaymentMethod,
    answer: Answer,
    now_ms: i64,
) -> laravel::Result<PaymentMethodVersion> {
    transaction::write(async || {
        let version = method.current().await?;
        if version.code_id != Some(answer.code_id) {
            let said = "The code was replaced meanwhile. Try the new one.";
            return Err(Refusal::conflict("code_replaced", "worked", said));
        }
        let mut settings = Settings::from(&version);
        settings.takes_amount = Some(answer.worked);
        method_versions::next(actor, version, settings, now_ms).await
    })
    .await
}
