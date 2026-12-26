//! A payment's reference number: which ones are taken, and when two are the same (026 research R5).

use laravel::db::sqlx::AssertSqlSafe;
use laravel::db::{self, Expr};

const LONGEST: usize = 64;

/// What is compared: `text` without spaces and hyphens, in capitals.
pub fn key(text: &str) -> String {
    let kept = text.chars().filter(|c| !matches!(c, ' ' | '-'));
    kept.map(|c| c.to_ascii_uppercase()).collect()
}

/// `typed` as it is stored; None when it is no reference.
pub fn valid(typed: &str) -> Option<&str> {
    let text = typed.trim();
    let allowed = |c: char| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-');
    let fits = text.len() <= LONGEST && text.chars().all(allowed);
    (fits && (6..=32).contains(&key(text).len())).then_some(text)
}

/// The last six digits of the InstaPay number `text`: apps show a different number of them.
pub fn end(text: &str) -> String {
    let digits: Vec<char> = text.chars().filter(char::is_ascii_digit).collect();
    digits[digits.len().saturating_sub(6)..].iter().collect()
}

/// [`key`] of `column`, written as the indexes on it are.
pub fn key_sql(column: &str) -> String {
    format!("upper(replace(replace({column}, ' ', ''), '-', ''))")
}

/// [`key_sql`] as an expression of a query.
pub fn key_of(column: &'static str) -> Expr {
    db::expr(db::raw!(AssertSqlSafe(key_sql(column))))
}
