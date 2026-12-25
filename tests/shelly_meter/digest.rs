//! The meter's side of its sign-in: numbers it gave, how often each was used, and wrong tries.

use app::support::sha256_hex;

use super::TRIES;

#[derive(Default)]
pub(crate) struct Session {
    given: u32,
    nonce: Option<String>,
    count: u32,
    wrong: u32,
}

pub(crate) enum Verdict {
    Welcome,
    /// Refused, with a new challenge.
    Challenge(String),
    Locked,
}

impl Session {
    pub fn check(
        &mut self,
        sign_in: Option<&str>,
        uri: &str,
        password: &str,
        realm: &str,
        nonce_for: u32,
    ) -> Verdict {
        if self.wrong >= TRIES {
            return Verdict::Locked;
        }
        let Some(sign_in) = sign_in else {
            return self.challenge(realm);
        };
        let nonce = field(sign_in, "nonce");
        let count = u32::from_str_radix(&field(sign_in, "nc"), 16).unwrap();
        let known = self.nonce.as_ref() == Some(&nonce);
        if !known || count <= self.count || count > nonce_for {
            return self.challenge(realm);
        }
        if field(sign_in, "response") != expected(sign_in, uri, password, realm) {
            self.wrong += 1;
            return self.challenge(realm);
        }
        self.count = count;
        self.wrong = 0;
        Verdict::Welcome
    }

    fn challenge(&mut self, realm: &str) -> Verdict {
        self.given += 1;
        self.count = 0;
        let nonce = format!("AAAAAABn{:04}+/=", self.given);
        let challenge =
            format!("Digest qop=\"auth\", realm=\"{realm}\", nonce=\"{nonce}\", algorithm=SHA-256");
        self.nonce = Some(nonce);
        Verdict::Challenge(challenge)
    }
}

/// RFC 7616, 3.4.1, for the user every Shelly has.
fn expected(sign_in: &str, uri: &str, password: &str, realm: &str) -> String {
    let hash = |text: String| sha256_hex(text.as_bytes());
    for (name, value) in [
        ("username", "admin"),
        ("realm", realm),
        ("uri", uri),
        ("qop", "auth"),
        ("algorithm", "SHA-256"),
    ] {
        assert_eq!(field(sign_in, name), value, "{name}");
    }
    let who = hash(format!("admin:{realm}:{password}"));
    let what = hash(format!("GET:{uri}"));
    let [nonce, nc, cnonce] = ["nonce", "nc", "cnonce"].map(|name| field(sign_in, name));
    hash(format!("{who}:{nonce}:{nc}:{cnonce}:auth:{what}"))
}

fn field(sign_in: &str, name: &str) -> String {
    let fields = sign_in.strip_prefix("Digest ").expect("a digest sign-in");
    fields
        .split(", ")
        .filter_map(|field| field.split_once('='))
        .find(|(n, _)| *n == name)
        .map(|(_, value)| value.trim_matches('"').to_owned())
        .unwrap_or_else(|| panic!("no {name}"))
}
