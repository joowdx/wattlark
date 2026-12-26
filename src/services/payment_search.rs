//! Finding a payment by a number from a receipt or from the owner's account (026 research R15).

use laravel::db::{self, Raw};

use crate::support::reference::key;

const SHORTEST: usize = 4;
/// What every app shows of an InstaPay number, whatever zeros it puts in front.
const INSTAPAY_DIGITS: usize = 6;

/// A number to search for, as [`key`] writes it.
#[derive(Clone, Debug)]
pub struct Number(String);

impl Number {
    /// None when `typed` is too short, or has more in it than letters, digits, spaces and hyphens.
    pub fn parse(typed: &str) -> Option<Self> {
        let key = key(typed.trim());
        let fits = key.len() >= SHORTEST && key.chars().all(|c| c.is_ascii_alphanumeric());
        fits.then_some(Self(key))
    }

    /// Those of `PaymentRows::query` that have it.
    pub fn found(&self) -> Raw {
        let part = format!("%{}%", self.0);
        let end = self.instapay_end();
        db::raw!(
            "(ref_key LIKE {part}
              OR replace(replace(instapay, ' ', ''), '-', '') LIKE {part}
              OR upper(replace(replace(read_reference, ' ', ''), '-', '')) LIKE {part}
              OR {end} IN (ref_key, instapay_key,
                           upper(replace(replace(read_reference, ' ', ''), '-', ''))))"
        )
    }

    /// The last digits of a number that may be an InstaPay number with more in front.
    fn instapay_end(&self) -> Option<&str> {
        let digits = self.0.chars().all(|c| c.is_ascii_digit());
        let before = self.0.len().checked_sub(INSTAPAY_DIGITS)?;
        (digits && before > 0).then(|| &self.0[before..])
    }
}
