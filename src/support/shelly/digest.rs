//! The digest sign-in of RFC 7616 with SHA-256.

use std::fmt;

use crate::services::meter_driver::Password;
use crate::support::sha256_hex;

/// Every Shelly has this one user.
const USERNAME: &str = "admin";

/// What a meter asks to be answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Challenge {
    realm: String,
    nonce: String,
    opaque: Option<String>,
}

impl Challenge {
    /// The challenge of one `WWW-Authenticate` header; none when it asks for anything but
    /// SHA-256 with `auth`.
    pub fn parse(header: &str) -> Option<Self> {
        let (mut realm, mut nonce, mut opaque) = (None, None, None);
        let (mut sha256, mut auth) = (false, false);
        for (name, value) in params(header)? {
            match name.to_ascii_lowercase().as_str() {
                "realm" => realm = Some(value.to_owned()),
                "nonce" => nonce = Some(value.to_owned()),
                "opaque" => opaque = Some(value.to_owned()),
                "algorithm" => sha256 = value.eq_ignore_ascii_case("SHA-256"),
                "qop" => auth = value.split(',').any(|q| q.trim() == "auth"),
                _ => {}
            }
        }
        (sha256 && auth).then_some(Self {
            realm: realm?,
            nonce: nonce?,
            opaque,
        })
    }
}

/// The `name=value` pairs of a digest challenge, without quotes.
fn params(header: &str) -> Option<Vec<(&str, &str)>> {
    let (scheme, mut rest) = header.trim().split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("digest") {
        return None;
    }
    let mut all = Vec::new();
    loop {
        rest = rest.trim_start_matches([' ', '\t', ',']);
        if rest.is_empty() {
            return Some(all);
        }
        let (name, after) = rest.split_once('=')?;
        let (value, left) = match after.strip_prefix('"') {
            Some(quoted) => quoted.split_once('"')?,
            None => after.split_once(',').unwrap_or((after, "")),
        };
        all.push((name.trim(), value.trim()));
        rest = left;
    }
}

/// A sign-in that goes on with one number of the meter, counting its requests.
pub(super) struct SignedIn {
    challenge: Challenge,
    password: Password,
    count: u32,
}

impl fmt::Debug for SignedIn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SignedIn({} requests)", self.count)
    }
}

impl SignedIn {
    pub fn new(challenge: Challenge, password: Password) -> Self {
        Self {
            challenge,
            password,
            count: 0,
        }
    }

    /// The `Authorization` header of the next GET of `uri`.
    pub fn header(&mut self, uri: &str) -> String {
        let mut random = [0u8; 16];
        rand::fill(&mut random);
        self.count += 1;
        self.header_with(uri, USERNAME, &hex::encode(random))
    }

    fn header_with(&self, uri: &str, username: &str, cnonce: &str) -> String {
        let Challenge {
            realm,
            nonce,
            opaque,
        } = &self.challenge;
        let nc = format!("{:08x}", self.count);
        let who = hash(&[username, realm, self.password.expose()]);
        let what = hash(&["GET", uri]);
        let response = hash(&[&who, nonce, &nc, cnonce, "auth", &what]);
        let opaque = opaque
            .as_ref()
            .map_or_else(String::new, |o| format!(", opaque=\"{o}\""));
        format!(
            "Digest username=\"{username}\", realm=\"{realm}\", uri=\"{uri}\", \
             algorithm=SHA-256, nonce=\"{nonce}\", nc={nc}, cnonce=\"{cnonce}\", qop=auth, \
             response=\"{response}\"{opaque}"
        )
    }
}

fn hash(parts: &[&str]) -> String {
    sha256_hex(parts.join(":").as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RFC 7616, section 3.9.1.
    const PUBLISHED: &str = "Digest realm=\"http-auth@example.org\", qop=\"auth, auth-int\", \
        algorithm=SHA-256, nonce=\"7ypf/xlj9XXwfDPEoM4URrv/xwf94BcCAzFZH4GiTo0v\", \
        opaque=\"FQhe/qaU925kfnzjCev0ciny7QMkPqMAFRtzCUYo5tdS\"";

    fn signed_in(header: &str) -> SignedIn {
        let challenge = Challenge::parse(header).unwrap();
        SignedIn::new(challenge, Password::new("Circle of Life".into()))
    }

    #[test]
    fn the_published_example_gives_its_published_answer() {
        let mut sign_in = signed_in(PUBLISHED);
        sign_in.count = 1;
        let cnonce = "f2/wE4q74E6zIJEtWaHKaf5wv/H5QzzpXusqGemxURZJ";
        let header = sign_in.header_with("/dir/index.html", "Mufasa", cnonce);
        for part in [
            "username=\"Mufasa\"",
            "uri=\"/dir/index.html\"",
            "nc=00000001",
            "qop=auth,",
            "response=\"753927fa0e85d155564e2e272a28d1802ca10daf4496794697cf8db5856cb6c1\"",
            "opaque=\"FQhe/qaU925kfnzjCev0ciny7QMkPqMAFRtzCUYo5tdS\"",
        ] {
            assert!(header.contains(part), "{part} in {header}");
        }
    }

    #[test]
    fn the_count_rises_with_each_request() {
        let mut sign_in = signed_in(PUBLISHED);
        for nc in ["nc=00000001,", "nc=00000002,", "nc=00000003,"] {
            let header = sign_in.header("/x");
            assert!(header.contains(nc), "{header}");
            assert!(header.contains("username=\"admin\""), "{header}");
        }
    }

    #[test]
    fn only_a_whole_challenge_with_sha_256_is_answered() {
        let shelly = "Digest qop=\"auth\", realm=\"shellyplus1pm-aabbcc000001\", \
                      nonce=\"AAAA=\", algorithm=SHA-256";
        let challenge = Challenge::parse(shelly).unwrap();
        assert_eq!(challenge.realm, "shellyplus1pm-aabbcc000001");
        assert_eq!(challenge.nonce, "AAAA=");
        assert_eq!(challenge.opaque, None);
        for not in [
            "",
            "Basic realm=\"x\"",
            "Digest qop=\"auth\", realm=\"x\", nonce=\"1\", algorithm=MD5",
            "Digest qop=\"auth\", realm=\"x\", nonce=\"1\"",
            "Digest qop=\"auth-int\", realm=\"x\", nonce=\"1\", algorithm=SHA-256",
            "Digest qop=\"auth\", realm=\"x\", algorithm=SHA-256",
            "Digest qop=\"auth\", realm=\"x, nonce=1, algorithm=SHA-256",
        ] {
            assert_eq!(Challenge::parse(not), None, "{not}");
        }
    }

    #[test]
    fn a_sign_in_never_shows_its_password() {
        let mut sign_in = signed_in(PUBLISHED);
        let shown = format!("{sign_in:?} {}", sign_in.header("/x"));
        assert!(!shown.contains("Circle"), "{shown}");
    }
}
