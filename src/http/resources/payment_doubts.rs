//! What does not fit between a payment and its receipt, in words with both values (026 research R7).

use laravel::str::Uuid;
use laravel::time::civil::{Date, Time};
use serde::Serialize;

use super::account_refs::{AccountRef, end_of};
use crate::models::{ReceiptState, Shop};
use crate::services::payment_rows::PaymentRow;
use crate::support::{Money, shop_time};

#[derive(Clone, Debug, Serialize)]
pub struct PaymentDoubt {
    pub short: String,
    pub text: String,
    /// The other payment, when both have the same number.
    #[serde(flatten)]
    pub other: Option<OtherPayment>,
}

#[derive(Clone, Debug, Serialize)]
pub struct OtherPayment {
    pub id: Uuid,
    pub name: String,
}

/// What a doubt needs besides the payment.
pub(super) struct Beside<'a> {
    pub shop: &'a Shop,
    pub method: Option<&'a str>,
    pub account: Option<&'a AccountRef>,
    pub twin: Option<OtherPayment>,
}

impl PaymentDoubt {
    /// All of `row`, the most important first.
    pub(super) fn of(row: &PaymentRow, beside: Beside<'_>) -> laravel::Result<Vec<Self>> {
        let Beside {
            shop,
            method,
            account,
            twin,
        } = beside;
        let doubts = [
            unfinished(row),
            amount(row, &shop.currency),
            paid_to(row, method.unwrap_or_default(), account),
            twin.map(same_number),
            date(row, &shop.time_zone)?,
        ];
        Ok(doubts.into_iter().flatten().collect())
    }

    fn new(short: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            short: short.into(),
            text: text.into(),
            other: None,
        }
    }
}

fn unfinished(row: &PaymentRow) -> Option<PaymentDoubt> {
    match row.state? {
        ReceiptState::Complete => None,
        ReceiptState::Processing => Some(PaymentDoubt::new(
            "Receipt says processing",
            "The receipt says that the payment is still processing.",
        )),
        ReceiptState::Failed => Some(PaymentDoubt::new(
            "Receipt says failed",
            "The receipt says that the payment failed.",
        )),
    }
}

fn amount(row: &PaymentRow, currency: &str) -> Option<PaymentDoubt> {
    let read = row.amount_read_minor.filter(|_| row.amount_differs())?;
    let (read, paid) = (Money(read), Money(row.amount_minor));
    let (read, paid) = (read.format(currency), paid.format(currency));
    Some(PaymentDoubt::new(
        format!("Receipt says {read}"),
        format!("The receipt says {read}. The payment is {paid}."),
    ))
}

fn paid_to(row: &PaymentRow, method: &str, account: Option<&AccountRef>) -> Option<PaymentDoubt> {
    if row.account_fits != Some(false) {
        return None;
    }
    let read = row.account.as_deref()?;
    let shops = account.map(AccountRef::end).unwrap_or_default();
    let read = match end_of(read).filter(|end| *end != shops) {
        Some(end) => format!("an account that ends in {end}"),
        None => read.to_owned(),
    };
    Some(PaymentDoubt::new(
        "Paid to another account",
        format!("The receipt was paid to {read}. {method} of the shop ends in {shops}."),
    ))
}

fn same_number(twin: OtherPayment) -> PaymentDoubt {
    let text = format!("{} was paid with the same number.", twin.name);
    PaymentDoubt {
        other: Some(twin),
        ..PaymentDoubt::new("Same number as another payment", text)
    }
}

fn date(row: &PaymentRow, zone: &str) -> laravel::Result<Option<PaymentDoubt>> {
    let read = row.read_day.as_deref().and_then(shop_time::date);
    let (Some(false), Some(read)) = (row.date_fits, read) else {
        return Ok(None);
    };
    let paid = shop_time::local_text(row.ts_ms, zone)?;
    let (paid_day, paid_time) = paid.split_at_checked(10).unwrap_or_default();
    let paid_day = shop_time::date(paid_day).unwrap_or(read);
    let day = |day: Date| match day.year() == paid_day.year() {
        true => day.strftime("%b %-d").to_string(),
        false => day.strftime("%b %-d, %Y").to_string(),
    };
    let at = |on: Date, time: Option<&str>| match time.and_then(clock) {
        Some(time) => format!("{}, {time}", day(on)),
        None => day(on),
    };
    let text = format!(
        "The receipt is from {}. The payment was taken on {}.",
        at(read, row.read_time.as_deref()),
        at(paid_day, paid_time.get(1..6)),
    );
    let short = format!("Receipt from {}", day(read));
    Ok(Some(PaymentDoubt::new(short, text)))
}

/// `16:15` as `4:15 PM`.
fn clock(time: &str) -> Option<String> {
    let time: Time = time.parse().ok()?;
    Some(time.strftime("%-I:%M %p").to_string())
}
