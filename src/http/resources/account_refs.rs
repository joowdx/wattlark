//! What a customer was shown to pay to (015 contracts/owner-web.md, 026 "A payment").

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{PaymentCode, PaymentMethodVersion};
use crate::support::payment_qr::{self, banks};

/// How many digits of an account are said.
const END: usize = 4;

#[derive(Clone, Debug, Serialize)]
#[serde(untagged)]
pub enum AccountRef {
    Code {
        /// Its name, or the code of a bank we have none for.
        bank: String,
        end: String,
    },
    Number {
        number: String,
    },
}

impl AccountRef {
    pub(super) fn new(
        version: &PaymentMethodVersion,
        codes: &HashMap<Uuid, PaymentCode>,
    ) -> Option<Self> {
        let Some(code) = version.code_id else {
            let number = version.number.clone()?;
            return Some(Self::Number { number });
        };
        let code = codes.get(&code)?;
        let bank = banks::suggested_name(&code.bank_id).unwrap_or(&code.bank_id);
        Some(Self::Code {
            bank: bank.to_owned(),
            end: payment_qr::account_end(&code.account).to_owned(),
        })
    }

    pub(super) fn end(&self) -> String {
        match self {
            Self::Code { end, .. } => end.clone(),
            Self::Number { number } => end_of(number).unwrap_or_else(|| number.clone()),
        }
    }
}

/// The last digits of `account`; None when they are hidden.
pub(super) fn end_of(account: &str) -> Option<String> {
    let marks = account
        .chars()
        .rev()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '*');
    let mut end: Vec<char> = marks.take(END).collect();
    end.reverse();
    (end.len() == END && !end.contains(&'*')).then(|| end.into_iter().collect())
}
