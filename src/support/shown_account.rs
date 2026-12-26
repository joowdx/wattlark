//! Whether an account that a receipt shows, `*` for each hidden digit, can be a given one (026
//! research R8). The app decides by the same examples, `tests/fixtures/receipt_checks.json`.

const ENOUGH_SHOWN: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Mobile,
    Account,
}

/// None when it cannot be said.
pub fn fits(shown: &str, account: &str) -> Option<bool> {
    let (shown_kind, shown) = read(shown)?;
    let (kind, account) = read(account)?;
    if shown_kind != kind || account.contains('*') {
        return None;
    }
    // Zeros in front are left out at will.
    let account = account.trim_start_matches('0');
    let Some((start, rest)) = shown.split_once('*') else {
        let enough = shown.len() >= ENOUGH_SHOWN;
        return enough.then(|| account.ends_with(shown.trim_start_matches('0')));
    };
    let end = rest.rsplit('*').next().unwrap_or_default();
    let enough = start.len() + end.len() >= ENOUGH_SHOWN;
    enough.then(|| account.starts_with(start.trim_start_matches('0')) && ends(account, end))
}

/// Whether `account`, without its zeros in front, ends in `end`.
fn ends(account: &str, end: &str) -> bool {
    account.ends_with(end) || account == end.trim_start_matches('0')
}

/// Its kind and its digits, those of a mobile number from `09`; None when it is neither.
fn read(text: &str) -> Option<(Kind, String)> {
    let signs = |c: &char| !matches!(c, ' ' | '-');
    let text: String = text.chars().filter(signs).collect();
    let (plus, digits) = match text.strip_prefix('+') {
        Some(rest) => (true, rest),
        None => (false, text.as_str()),
    };
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit() || c == '*') {
        return None;
    }
    let abroad = digits.starts_with("639") && (plus || digits.len() == 12);
    Some(if abroad {
        (Kind::Mobile, format!("0{}", &digits[2..]))
    } else if digits.starts_with("09") && digits.len() == 11 {
        (Kind::Mobile, digits.to_owned())
    } else {
        (Kind::Account, digits.to_owned())
    })
}
