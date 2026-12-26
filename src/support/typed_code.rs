//! A one-time code that a person copies by hand: how it is made and how it is read back. Tablet
//! enrolment (010 research R4) and first-time setup (023 research R2) use it.

/// Crockford's base32: no I, L, O or U, so a typed code is never misread.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// A new random code, as it is shown: `XXXX-XXXX`.
pub fn make() -> String {
    let mut bytes = [0u8; 8];
    rand::fill(&mut bytes);
    let raw: String = bytes
        .iter()
        .map(|b| ALPHABET[usize::from(b % 32)] as char)
        .collect();
    format!("{}-{}", &raw[..4], &raw[4..])
}

/// Upper case, separators dropped, and the letters people mistype for digits mapped back.
pub fn normalise(typed: &str) -> String {
    typed
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| match c.to_ascii_uppercase() {
            'O' => '0',
            'I' | 'L' => '1',
            c => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{make, normalise};

    #[test]
    fn a_typed_code_reads_like_the_shown_one() {
        assert_eq!(normalise("ab0c-defg"), "AB0CDEFG");
        assert_eq!(normalise(" abOc defg "), "AB0CDEFG");
        assert_eq!(normalise("1lI0-oOOO"), "11100000");
    }

    #[test]
    fn a_made_code_is_shown_in_two_groups_and_reads_as_itself() {
        let code = make();
        assert_eq!(code.len(), 9);
        assert_eq!(code.find('-'), Some(4));
        assert_eq!(normalise(&code), code.replace('-', ""));
    }
}
