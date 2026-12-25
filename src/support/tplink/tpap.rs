//! TPAP: an HTTP discover, a SPAKE2+ login in two steps, then an AES-128-CCM session.

use async_trait::async_trait;
use serde_json::Value;

use super::credential::credential;
use super::crypto::{base64_decode, base64_encode};
use super::discovery;
use super::errors::{http_error, response_error};
use super::spake2p::{self, Proof};
use super::tpap_login::{discover, step};
use super::{Random, system_random};
use crate::services::{Credentials, DriverError, Handshake, Transport};
use crate::support::lan_http;

pub use super::tpap_cipher::TpapCipher;

const MAX_ITERATIONS: i64 = 100_000;
/// md5("admin"): TPAP always logs in as `admin`, never as the account email.
const USERNAME: &str = "21232f297a57a5a743894a0e4a801fc3";

pub struct Tpap {
    random: Random,
    announce_port: u16,
    session: Option<Session>,
}

struct Session {
    url: String,
    cipher: TpapCipher,
}

impl Tpap {
    pub fn new() -> Self {
        Self::with_random(system_random())
    }

    /// A TPAP client whose user_random and secret scalar come from `random`.
    pub fn with_random(random: Random) -> Self {
        Self {
            random,
            announce_port: discovery::PORT,
            session: None,
        }
    }

    /// Asks for the device's announcement on `port` instead of the discovery port.
    pub fn announcing_on(mut self, port: u16) -> Self {
        self.announce_port = port;
        self
    }

    fn scalar(&mut self) -> p256::Scalar {
        loop {
            let mut wide = [0u8; 48];
            (self.random)(&mut wide);
            let x = spake2p::reduce(&wide);
            if x != p256::Scalar::ZERO {
                return x;
            }
        }
    }

    async fn login(
        &mut self,
        ip: &str,
        credentials: &Credentials,
    ) -> Result<Handshake, DriverError> {
        let Some(info) = discover(ip, self.announce_port).await? else {
            return Ok(Handshake::NotOffered);
        };
        let url = info.url(ip)?;
        let passcode_type = info.passcode_type()?;
        let mut user_random = [0u8; 32];
        (self.random)(&mut user_random);
        let register = format!(
            r#"{{"method":"login","params":{{"cipher_suites":[1],"encryption":["aes_128_ccm"],"passcode_type":"{passcode_type}","sub_method":"pake_register","user_random":"{}","username":"{USERNAME}"}}}}"#,
            base64_encode(&user_random)
        );
        let registered = step(&url, "pake_register", &register).await?;
        let proof = self.prove(&registered, &user_random, credentials)?;
        let share = format!(
            r#"{{"method":"login","params":{{"sub_method":"pake_share","user_confirm":"{}","user_share":"{}"}}}}"#,
            base64_encode(&proof.confirm),
            base64_encode(&proof.share)
        );
        let shared = step(&url, "pake_share", &share).await?;
        let invalid = |f: &str| serde(&format!("missing or invalid field `{f}`"));
        let dev_confirm = shared["dev_confirm"]
            .as_str()
            .ok_or_else(|| invalid("dev_confirm"))?;
        let stok = shared["stok"].as_str().ok_or_else(|| invalid("stok"))?;
        let start_seq = shared["start_seq"]
            .as_i64()
            .ok_or_else(|| invalid("start_seq"))?;
        let start_seq = i32::try_from(start_seq)
            .map_err(|_| serde("invalid value for field `start_seq`, expected i32"))?;
        if base64("dev_confirm", dev_confirm)? != proof.expected_confirm {
            tracing::warn!(
                device = ip,
                "the meter's TPAP confirmation does not match the password"
            );
            return Err(DriverError::Auth);
        }
        self.session = Some(Session {
            url: format!("{url}/stok={stok}/ds"),
            cipher: TpapCipher::new(&proof.keys.shared_key, start_seq),
        });
        Ok(Handshake::Established)
    }

    fn prove(
        &mut self,
        registered: &Value,
        user_random: &[u8],
        credentials: &Credentials,
    ) -> Result<Proof, DriverError> {
        for (field, string) in [
            ("dev_random", true),
            ("dev_salt", true),
            ("dev_share", true),
            ("cipher_suites", false),
            ("iterations", false),
            ("encryption", true),
        ] {
            let value = &registered[field];
            if value.is_null() {
                return Err(serde(&format!("missing field `{field}`")));
            }
            if (string && !value.is_string()) || (!string && !value.is_i64()) {
                let kind = if string { "string" } else { "int" };
                return Err(serde(&format!(
                    "invalid type for field `{field}`, expected {kind}"
                )));
            }
        }
        let suite = registered["cipher_suites"].as_i64().unwrap();
        if suite != 1 {
            return Err(response_error(&format!(
                "The device picked cipher suite {suite}, which is not supported"
            )));
        }
        let encryption = registered["encryption"].as_str().unwrap();
        if encryption != "aes_128_ccm" {
            return Err(response_error(&format!(
                "The device picked the `{encryption}` encryption, which is not supported"
            )));
        }
        let iterations = registered["iterations"].as_i64().unwrap();
        if !(1..=MAX_ITERATIONS).contains(&iterations) {
            return Err(response_error(&format!(
                "The device asks for {iterations} PBKDF2 iterations, which is outside of 1 to {MAX_ITERATIONS}"
            )));
        }
        let field = |name: &str| base64(name, registered[name].as_str().unwrap());
        let dev_random = field("dev_random")?;
        if dev_random.len() != 32 {
            return Err(response_error(&format!(
                "The device's `dev_random` of {} bytes is not 32 bytes long",
                dev_random.len()
            )));
        }
        let (salt, dev_share) = (field("dev_salt")?, field("dev_share")?);
        let credential = credential(credentials.password.expose(), registered.get("extra_crypt"))?;
        let (w0, w1) = spake2p::w0_w1(credential.as_bytes(), &salt, iterations as u32);
        let context = spake2p::context(user_random, &dev_random);
        let x = self.scalar();
        spake2p::prove(&context, b"", b"", &x, &w0, &w1, &dev_share)
    }
}

impl Default for Tpap {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Transport for Tpap {
    fn name(&self) -> &'static str {
        "tpap"
    }

    async fn handshake(
        &mut self,
        ip: &str,
        credentials: &Credentials,
    ) -> Result<Handshake, DriverError> {
        self.session = None;
        self.login(ip, credentials).await
    }

    async fn request(&mut self, body: &[u8]) -> Result<Vec<u8>, DriverError> {
        let Some(session) = self.session.as_mut() else {
            return Err(DriverError::Protocol(
                "TPAP session not initialized (login first)".into(),
            ));
        };
        let seq = session.cipher.seq();
        let payload = session.cipher.encrypt(body);
        let headers = [("content-type", "application/octet-stream")];
        let url = &session.url;
        let reply = lan_http::post(url, &headers, &payload)
            .await
            .map_err(|e| e.at(url))?;
        match reply.status {
            401 | 403 => return Err(DriverError::Auth),
            _ if !reply.ok() => return Err(http_error(reply.status, "Request failed")),
            _ => {}
        }
        // Decrypt first and look for JSON second: a ciphertext starts with `{` whenever the
        // first byte of its sequence number is 0x7B.
        session.cipher.decrypt(seq, &reply.body).map_err(|e| {
            let answer: Value = serde_json::from_slice(&reply.body).unwrap_or_default();
            match answer["error_code"].as_i64() {
                // A device that no longer knows the session answers in plain JSON.
                Some(code) if code != 0 => DriverError::Auth,
                _ => response_error(&format!(
                    "The response could not be decrypted: {}",
                    detail(e)
                )),
            }
        })
    }
}

fn base64(field: &str, value: &str) -> Result<Vec<u8>, DriverError> {
    base64_decode(value)
        .filter(|bytes| value.is_empty() || base64_encode(bytes) == value)
        .ok_or_else(|| response_error(&format!("The device's `{field}` is not valid base64")))
}

pub(super) fn serde(message: &str) -> DriverError {
    DriverError::Protocol(message.to_string())
}

fn detail(error: DriverError) -> String {
    match error {
        DriverError::Protocol(m) | DriverError::Unreachable(m) => m,
        other => other.to_string(),
    }
}
