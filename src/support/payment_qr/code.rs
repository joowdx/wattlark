//! What a code says and whether it can be used (015 FR-009): a Philippine code of one account that
//! takes any number of payments of any amount.

use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use super::CodeRefusal;
use super::fields::{self, value};
use crate::support::Money;

const MAX_CHARS: usize = 512;

/// The number of the account field, the scheme named in it, and what kind of account that is.
const ACCOUNTS: [(&str, &str, CodeKind); 2] = [
    ("27", "com.p2pqrpay", CodeKind::Personal),
    ("28", "ph.ppmi.p2m", CodeKind::Business),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CodeKind {
    Personal,
    Business,
}

/// A code that passed every check. There is no other way to make one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaymentCode {
    content: String,
    fields: Vec<(String, String)>,
    kind: CodeKind,
    bank_id: String,
    account: String,
}

impl PaymentCode {
    pub fn read(content: &str) -> Result<Self, CodeRefusal> {
        if !content.starts_with("000201") {
            return Err(CodeRefusal::NotPaymentCode);
        }
        if content.chars().count() > MAX_CHARS || !fields::checked(content) {
            return Err(CodeRefusal::Damaged);
        }
        let fields = fields::split(content).ok_or(CodeRefusal::Damaged)?;
        if value(&fields, "58") != Some("PH") || value(&fields, "53") != Some("608") {
            return Err(CodeRefusal::NotPhilippine);
        }
        let (kind, parts) = account_field(&fields)?;
        let part = |id| value(&parts, id).filter(|v| !v.is_empty());
        let account = [part("03"), part("04")]
            .map(Option::unwrap_or_default)
            .join("/");
        let (Some(bank), false) = (part("01"), account == "/") else {
            return Err(CodeRefusal::NoAccount);
        };
        if value(&fields, "01") != Some("11") || value(&fields, "54").is_some() {
            return Err(CodeRefusal::OnePayment);
        }
        Ok(Self {
            content: content.to_owned(),
            kind,
            bank_id: bank.to_owned(),
            account,
            fields,
        })
    }

    pub fn content(&self) -> &str {
        &self.content
    }

    pub fn kind(&self) -> CodeKind {
        self.kind
    }

    /// The bank's or e-wallet's identification code; `banks` suggests a name for it.
    pub fn bank_id(&self) -> &str {
        &self.bank_id
    }

    /// Parts 03 and 04 of the account field, which together tell the bank's accounts apart.
    pub fn account(&self) -> &str {
        &self.account
    }

    /// The last characters of the account, enough for its owner to know it.
    pub fn account_end(&self) -> &str {
        account_end(&self.account)
    }

    /// The account's name as the code has it, often partly hidden by the bank.
    pub fn account_name(&self) -> Option<&str> {
        value(&self.fields, "59")
            .map(str::trim)
            .filter(|name| !name.is_empty())
    }

    pub fn same_account(&self, other: &Self) -> bool {
        self.bank_id == other.bank_id && self.account == other.account
    }

    /// The text for one payment of `amount`: field 01 says so, field 54 holds the amount, and
    /// everything else is as it was (FR-018), or there is no text.
    pub fn with_amount(&self, amount: Money) -> Option<String> {
        if amount.0 <= 0 {
            return None;
        }
        let mut fields = self.fields.clone();
        fields.iter_mut().find(|(id, _)| id == "01")?.1 = "12".to_owned();
        let currency = fields.iter().position(|(id, _)| id == "53")?;
        let decimal = format!("{}.{:02}", amount.0 / 100, amount.0 % 100);
        fields.insert(currency + 1, ("54".to_owned(), decimal));
        let text = fields::join(&fields);
        self.only_amount_differs(&text).then_some(text)
    }

    fn only_amount_differs(&self, text: &str) -> bool {
        let rest = |fields: &[(String, String)]| -> Vec<(String, String)> {
            fields
                .iter()
                .filter(|(id, _)| !["01", "54", fields::CHECK].contains(&id.as_str()))
                .cloned()
                .collect()
        };
        fields::split(text).is_some_and(|new| rest(&new) == rest(&self.fields))
    }
}

/// The number of an account as [`PaymentCode::account`] gives it: part 04, or 03 without one.
pub fn account_number(account: &str) -> &str {
    let account = account.trim_end_matches('/');
    account.rsplit('/').next().unwrap_or(account)
}

/// The end of [`account_number`].
pub fn account_end(account: &str) -> &str {
    let number = account_number(account);
    let start = number.char_indices().nth_back(3).map_or(0, |(at, _)| at);
    &number[start..]
}

/// The parts of the one account field of a known scheme.
fn account_field(
    fields: &[(String, String)],
) -> Result<(CodeKind, Vec<(String, String)>), CodeRefusal> {
    let mut present = ACCOUNTS
        .iter()
        .filter_map(|(id, scheme, kind)| Some((value(fields, id)?, *scheme, *kind)));
    let (Some((field, scheme, kind)), None) = (present.next(), present.next()) else {
        return Err(CodeRefusal::UnknownKind);
    };
    let parts = fields::split(field).ok_or(CodeRefusal::Damaged)?;
    if value(&parts, "00") != Some(scheme) {
        return Err(CodeRefusal::UnknownKind);
    }
    Ok((kind, parts))
}
