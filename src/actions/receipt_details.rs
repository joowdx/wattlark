//! What the app read from the receipt of a payment (026 US5), stored with the payment. What breaks
//! its rule is left out: a payment is never refused for its receipt (FR-020).

use laravel::model::create;
use laravel::str::Uuid;

use super::Made;
use crate::models::{PaymentMethodVersion, ReceiptDetail, ReceiptState, Shop};
use crate::services::receipt_checks;
use crate::support::{reference, shop_time};

const LONGEST: usize = 64;
const LONGEST_NAME: usize = 100;

/// The details as they were sent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewReceipt {
    pub reference: Option<String>,
    pub instapay: Option<String>,
    pub day: Option<String>,
    pub time: Option<String>,
    pub account: Option<String>,
    pub account_name: Option<String>,
    pub fee_minor: Option<i64>,
    pub state: Option<ReceiptState>,
}

/// Details that keep their rules, and whether they fit the payment.
pub struct Checked {
    receipt: NewReceipt,
    account_fits: Option<bool>,
    date_fits: Option<bool>,
}

/// What is left of `receipt`, compared with a payment of `shop` by `version`; None when nothing is.
pub async fn check(
    receipt: NewReceipt,
    shop: &Shop,
    version: &PaymentMethodVersion,
    made: &Made,
) -> laravel::Result<Option<Checked>> {
    let Some(receipt) = receipt.cleaned() else {
        return Ok(None);
    };
    let account_fits = match &receipt.account {
        Some(account) => receipt_checks::account_fits(account, version).await?,
        None => None,
    };
    let date_fits = match &receipt.day {
        Some(day) if made.certain => {
            let time = receipt.time.as_deref();
            receipt_checks::date_fits(day, time, made.ms, &shop.time_zone)?
        }
        _ => None,
    };
    Ok(Some(Checked {
        receipt,
        account_fits,
        date_fits,
    }))
}

impl NewReceipt {
    /// The details that keep their rules; None when there are none.
    fn cleaned(self) -> Option<Self> {
        let day = self.day.filter(|day| shop_time::date(day).is_some());
        let kept = Self {
            reference: text(self.reference, LONGEST),
            instapay: text(self.instapay, LONGEST).filter(|n| !reference::end(n).is_empty()),
            time: self.time.filter(|time| day.is_some() && is_time(time)),
            day,
            account: text(self.account, LONGEST),
            account_name: text(self.account_name, LONGEST_NAME),
            fee_minor: self.fee_minor.filter(|fee| *fee >= 0),
            state: self.state,
        };
        (kept != Self::default()).then_some(kept)
    }
}

fn text(text: Option<String>, longest: usize) -> Option<String> {
    let text = text?.trim().to_owned();
    (1..=longest)
        .contains(&text.chars().count())
        .then_some(text)
}

/// `HH:MM` of a day.
fn is_time(text: &str) -> bool {
    let two = |part: &str, below: u8| {
        let digits = part.len() == 2 && part.bytes().all(|b| b.is_ascii_digit());
        digits && part.parse().is_ok_and(|n: u8| n < below)
    };
    let parts = text.split_once(':');
    parts.is_some_and(|(hour, minute)| two(hour, 24) && two(minute, 60))
}

/// The payment that was just stored: a later payment, or the sale itself.
#[derive(Clone, Copy, Debug)]
pub struct Paid {
    pub shop: Uuid,
    pub sale: Uuid,
    pub later: Option<Uuid>,
}

/// Stores the details `checked`, in the transaction of their payment.
pub async fn keep(paid: Paid, checked: Option<Checked>) -> laravel::Result<Option<ReceiptDetail>> {
    let Some(checked) = checked else {
        return Ok(None);
    };
    let receipt = checked.receipt;
    let detail = create!(ReceiptDetail {
        shop_id: paid.shop,
        sale_id: paid.sale,
        payment_id: paid.later,
        reference: receipt.reference,
        instapay_key: receipt.instapay.as_deref().map(reference::end),
        instapay: receipt.instapay,
        read_day: receipt.day,
        read_time: receipt.time,
        account: receipt.account,
        account_name: receipt.account_name,
        fee_minor: receipt.fee_minor,
        state: receipt.state,
        account_fits: checked.account_fits,
        date_fits: checked.date_fits,
    })
    .await?;
    Ok(Some(detail))
}
