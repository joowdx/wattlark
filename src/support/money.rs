//! An amount in whole centavos (003 research R3). Integer arithmetic keeps every total exact.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Hash)]
pub struct Money(pub i64);

impl Money {
    /// `1240`, `1240.5` or `1240.50`; no sign, separator, symbol or spaces.
    pub fn parse(text: &str) -> Option<Self> {
        let (whole, cents) = match text.split_once('.') {
            Some((w, c)) if (1..=2).contains(&c.len()) => (w, c),
            Some(_) => return None,
            None => (text, ""),
        };
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        if !digits(whole) || !(cents.is_empty() || digits(cents)) {
            return None;
        }
        let cents = match cents.len() {
            0 => 0,
            1 => cents.parse::<i64>().ok()? * 10,
            _ => cents.parse::<i64>().ok()?,
        };
        whole
            .parse::<i64>()
            .ok()?
            .checked_mul(100)?
            .checked_add(cents)
            .map(Self)
    }

    pub fn checked_add(self, other: Self) -> Option<Self> {
        self.0.checked_add(other.0).map(Self)
    }

    pub fn checked_mul(self, quantity: i64) -> Option<Self> {
        self.0.checked_mul(quantity).map(Self)
    }

    /// `₱1,240.50` for `PHP`; a currency without a symbol is written as its code.
    pub fn format(self, currency: &str) -> String {
        let sign = if self.0 < 0 { "-" } else { "" };
        let abs = self.0.unsigned_abs();
        let whole = (abs / 100).to_string();
        let mut grouped = String::with_capacity(whole.len() + whole.len() / 3);
        for (i, c) in whole.chars().enumerate() {
            if i > 0 && (whole.len() - i).is_multiple_of(3) {
                grouped.push(',');
            }
            grouped.push(c);
        }
        let symbol = match currency {
            "PHP" => "₱".to_string(),
            "USD" => "$".to_string(),
            "EUR" => "€".to_string(),
            code => format!("{code} "),
        };
        format!("{sign}{symbol}{grouped}.{:02}", abs % 100)
    }
}

/// The plain form a form field takes back: `1240.50`.
impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.0 < 0 { "-" } else { "" };
        let abs = self.0.unsigned_abs();
        write!(f, "{sign}{}.{:02}", abs / 100, abs % 100)
    }
}
