//! The outer form of a code: numbered fields, each a two-digit number, a two-digit length in
//! characters and a value, with check digits (CRC-16/CCITT-FALSE) in the last one. The account
//! field holds parts of the same form.

pub const CHECK: &str = "63";

/// The fields of a text in their order, or None when they do not add up or one comes twice.
pub fn split(text: &str) -> Option<Vec<(String, String)>> {
    let mut fields: Vec<(String, String)> = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let (id, after) = take(rest, 2)?;
        let (length, after) = take(after, 2)?;
        if !digits(id) || !digits(length) || value(&fields, id).is_some() {
            return None;
        }
        let (field, after) = take(after, length.parse().ok()?)?;
        fields.push((id.to_owned(), field.to_owned()));
        rest = after;
    }
    Some(fields)
}

/// The text of `fields` with the check digits computed again.
pub fn join(fields: &[(String, String)]) -> String {
    let mut text: String = fields
        .iter()
        .filter(|(id, _)| id != CHECK)
        .map(|(id, value)| format!("{id}{:02}{value}", value.chars().count()))
        .collect();
    text.push_str(CHECK);
    text.push_str("04");
    let digits = check_digits(&text);
    text.push_str(&digits);
    text
}

pub fn value<'a>(fields: &'a [(String, String)], id: &str) -> Option<&'a str> {
    fields
        .iter()
        .find(|(known, _)| known == id)
        .map(|(_, value)| value.as_str())
}

/// Whether the text ends in the check digits of everything before them.
pub fn checked(text: &str) -> bool {
    let Some(at) = text
        .len()
        .checked_sub(4)
        .filter(|at| text.is_char_boundary(*at))
    else {
        return false;
    };
    let (body, digits) = text.split_at(at);
    body.ends_with("6304") && check_digits(body).eq_ignore_ascii_case(digits)
}

fn check_digits(text: &str) -> String {
    let crc = text.bytes().fold(0xFFFF_u16, |crc, byte| {
        (0..8).fold(crc ^ (u16::from(byte) << 8), |crc, _| {
            let shifted = crc << 1;
            if crc & 0x8000 == 0 {
                shifted
            } else {
                shifted ^ 0x1021
            }
        })
    });
    format!("{crc:04X}")
}

/// The first `count` characters and what follows them.
fn take(text: &str, count: usize) -> Option<(&str, &str)> {
    let end = text
        .char_indices()
        .map(|(at, _)| at)
        .chain([text.len()])
        .nth(count)?;
    Some(text.split_at(end))
}

fn digits(text: &str) -> bool {
    text.bytes().all(|b| b.is_ascii_digit())
}
