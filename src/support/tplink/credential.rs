//! The password as a TPAP device holds it, by the transform its `extra_crypt` names.

use serde_json::Value;
use sha2::{Digest, Sha256};

use super::crypto;
use super::errors::{response_error, sorted_json};
use crate::services::DriverError;

pub fn credential(password: &str, extra_crypt: Option<&Value>) -> Result<String, DriverError> {
    let Some(extra) = extra_crypt.filter(|v| !v.is_null()) else {
        return Err(response_error(
            "The device asks for no password transform (`extra_crypt`), which is not supported yet",
        ));
    };
    let params = &extra["params"];
    let shadow = extra["type"] == "password_shadow";
    match params["passwd_id"].as_i64() {
        Some(2) if shadow => Ok(hex(&crypto::sha1(password.as_bytes()))),
        Some(4) if shadow => Ok(password.to_string()),
        Some(5) if shadow && params["passwd_salt"].is_string() => {
            let rounds = params["passwd_rounds"]
                .as_u64()
                .filter(|&r| r <= 0xFFFF_FFFF);
            sha256_crypt(password, params["passwd_salt"].as_str().unwrap(), rounds)
        }
        _ => Err(response_error(&format!(
            "The device asks for a password transform that is not supported yet: {}",
            sorted_json(extra)
        ))),
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// crypt(3) `$5$` (Drepper's SHA-crypt), with the salt cut to 16 characters.
pub fn sha256_crypt(
    password: &str,
    salt: &str,
    rounds: Option<u64>,
) -> Result<String, DriverError> {
    let rounds = rounds.unwrap_or(5000);
    if !(1000..=999_999_999).contains(&rounds) {
        return Err(DriverError::Protocol(format!(
            "Invalid SHA-256-crypt rounds {rounds}"
        )));
    }
    let salt: String = salt.chars().take(16).collect();
    let (p, s) = (password.as_bytes(), salt.as_bytes());

    let b = crypto::sha256(&[p, s, p]);
    let mut a = Sha256::new();
    a.update(p);
    a.update(s);
    a.update(repeat(&b, p.len()));
    let mut n = p.len();
    while n > 0 {
        a.update(if n & 1 == 1 { &b[..] } else { p });
        n >>= 1;
    }
    let a: [u8; 32] = a.finalize().into();

    let p_bytes = repeat(&crypto::sha256(&vec![p; p.len()]), p.len());
    let s_bytes = repeat(&crypto::sha256(&vec![s; 16 + a[0] as usize]), s.len());

    let mut c = a;
    for i in 0..rounds {
        let mut h = Sha256::new();
        h.update(if i % 2 == 1 { &p_bytes[..] } else { &c[..] });
        if i % 3 != 0 {
            h.update(&s_bytes);
        }
        if i % 7 != 0 {
            h.update(&p_bytes);
        }
        h.update(if i % 2 == 1 { &c[..] } else { &p_bytes[..] });
        c = h.finalize().into();
    }

    let mut out = String::from("$5$");
    if rounds != 5000 {
        out.push_str(&format!("rounds={rounds}$"));
    }
    out.push_str(&salt);
    out.push('$');
    const ORDER: [(usize, usize, usize); 10] = [
        (0, 10, 20),
        (21, 1, 11),
        (12, 22, 2),
        (3, 13, 23),
        (24, 4, 14),
        (15, 25, 5),
        (6, 16, 26),
        (27, 7, 17),
        (18, 28, 8),
        (9, 19, 29),
    ];
    for (x, y, z) in ORDER {
        push_b64(&mut out, c[x], c[y], c[z], 4);
    }
    push_b64(&mut out, 0, c[31], c[30], 3);
    Ok(out)
}

/// `digest` repeated and cut to `len` bytes.
fn repeat(digest: &[u8], len: usize) -> Vec<u8> {
    digest.iter().copied().cycle().take(len).collect()
}

fn push_b64(out: &mut String, b2: u8, b1: u8, b0: u8, n: usize) {
    const CRYPT: &[u8; 64] = b"./0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
    let mut w = u32::from(b2) << 16 | u32::from(b1) << 8 | u32::from(b0);
    for _ in 0..n {
        out.push(CRYPT[(w & 63) as usize] as char);
        w >>= 6;
    }
}
