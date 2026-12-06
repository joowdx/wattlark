use serde::Serialize;

use crate::support::Money;

/// `Money = {minor, text}`: the amount and its words in the shop's currency; React does no money
/// arithmetic (003 research R3).
#[derive(Clone, Debug, Serialize)]
pub struct MoneyResource {
    pub minor: i64,
    pub text: String,
}

impl MoneyResource {
    pub fn new(amount: Money, currency: &str) -> Self {
        Self {
            minor: amount.0,
            text: amount.format(currency),
        }
    }
}
