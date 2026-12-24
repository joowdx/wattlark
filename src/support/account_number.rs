//! The number of an account that a customer types to pay (015 data-model.md
//! payment_method_versions.number). It is kept as the owner typed it and compared with no bank.

/// `typed` without the spaces around it, or None when it is no such number: an optional `+`, then
/// 4 to 30 digits with spaces and hyphens between them, at most 60 characters.
pub fn account_number(typed: &str) -> Option<&str> {
    let typed = typed.trim();
    let groups = typed.strip_prefix('+').unwrap_or(typed);
    let digits = groups.chars().filter(char::is_ascii_digit).count();
    let only_these = |c: char| c.is_ascii_digit() || matches!(c, ' ' | '-');
    let ends_in_digits =
        groups.starts_with(|c: char| c.is_ascii_digit()) && !groups.ends_with([' ', '-']);
    let allowed = groups.chars().all(only_these)
        && ends_in_digits
        && (4..=30).contains(&digits)
        && typed.len() <= 60;
    allowed.then_some(typed)
}
