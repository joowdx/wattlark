//! KLAP: two hashed handshakes and an AES-128-CBC session signed with SHA-256.

use aes::Aes128;
use aes::cipher::{BlockCipherDecrypt, BlockCipherEncrypt, KeyInit};
use async_trait::async_trait;

use super::crypto::{sha1, sha256};
use super::errors::{http_error, response_error};
use super::{Random, system_random};
use crate::services::{Credentials, DriverError, Handshake, Transport};
use crate::support::lan_http::{self, Reply};

const SESSION_COOKIE: &str = "TP_SESSIONID";

pub struct KlapCipher {
    key: [u8; 16],
    iv: [u8; 12],
    seq: i32,
    sig: [u8; 28],
}

impl KlapCipher {
    pub fn auth_hash(login: &str, password: &str) -> [u8; 32] {
        sha256(&[&sha1(login.as_bytes()), &sha1(password.as_bytes())])
    }

    /// What the device answers after its remote seed in handshake1.
    pub fn handshake1_hash(local: &[u8], remote: &[u8], auth: &[u8]) -> [u8; 32] {
        sha256(&[local, remote, auth])
    }

    pub fn handshake2_payload(local: &[u8], remote: &[u8], auth: &[u8]) -> [u8; 32] {
        sha256(&[remote, local, auth])
    }

    pub fn new(local: &[u8], remote: &[u8], auth: &[u8]) -> Self {
        let lh = [local, remote, auth].concat();
        let iv_hash = sha256(&[b"iv", &lh]);
        Self {
            key: sha256(&[b"lsk", &lh])[..16].try_into().unwrap(),
            iv: iv_hash[..12].try_into().unwrap(),
            seq: i32::from_be_bytes(iv_hash[28..].try_into().unwrap()),
            sig: sha256(&[b"ldk", &lh])[..28].try_into().unwrap(),
        }
    }

    pub fn key(&self) -> &[u8; 16] {
        &self.key
    }

    pub fn sig(&self) -> &[u8; 28] {
        &self.sig
    }

    pub fn seq(&self) -> i32 {
        self.seq
    }

    pub fn iv_for(&self, seq: i32) -> [u8; 16] {
        let mut iv = [0u8; 16];
        iv[..12].copy_from_slice(&self.iv);
        iv[12..].copy_from_slice(&seq.to_be_bytes());
        iv
    }

    /// Advances the sequence number and encrypts `plain` under it.
    pub fn encrypt(&mut self, plain: &[u8]) -> (i32, Vec<u8>) {
        self.seq = self.seq.wrapping_add(1);
        (self.seq, self.encrypt_at(self.seq, plain))
    }

    pub fn encrypt_at(&self, seq: i32, plain: &[u8]) -> Vec<u8> {
        let aes = Aes128::new(&self.key.into());
        let pad = 16 - plain.len() % 16;
        let mut data = [plain, &vec![pad as u8; pad]].concat();
        let mut prev = self.iv_for(seq);
        for block in data.chunks_mut(16) {
            block.iter_mut().zip(prev).for_each(|(b, p)| *b ^= p);
            let mut b: [u8; 16] = (&*block).try_into().unwrap();
            aes.encrypt_block((&mut b).into());
            block.copy_from_slice(&b);
            prev = b;
        }
        let signature = sha256(&[&self.sig, &seq.to_be_bytes(), &data]);
        [&signature[..], &data].concat()
    }

    pub fn decrypt(&self, seq: i32, body: &[u8]) -> Result<Vec<u8>, DriverError> {
        let other = |m: String| DriverError::Protocol(m);
        if body.len() < 32 {
            return Err(other(format!(
                "Response of {} bytes is shorter than its 32-byte signature",
                body.len()
            )));
        }
        let data = &body[32..];
        let failed = || other("Decryption error: Error".into());
        if data.is_empty() || !data.len().is_multiple_of(16) {
            return Err(failed());
        }
        let aes = Aes128::new(&self.key.into());
        let mut prev = self.iv_for(seq);
        let mut plain = Vec::with_capacity(data.len());
        for block in data.chunks(16) {
            let mut b: [u8; 16] = block.try_into().unwrap();
            aes.decrypt_block((&mut b).into());
            plain.extend(b.iter().zip(prev).map(|(b, p)| b ^ p));
            prev = block.try_into().unwrap();
        }
        let pad = *plain.last().unwrap() as usize;
        if pad == 0
            || pad > 16
            || plain[plain.len() - pad..]
                .iter()
                .any(|&b| b as usize != pad)
        {
            return Err(failed());
        }
        plain.truncate(plain.len() - pad);
        if std::str::from_utf8(&plain).is_err() {
            return Err(other("invalid utf-8 sequence in decrypted response".into()));
        }
        Ok(plain)
    }
}

pub struct Klap {
    random: Random,
    session: Option<Session>,
}

struct Session {
    address: String,
    cookie: String,
    cipher: KlapCipher,
}

impl Klap {
    pub fn new() -> Self {
        Self::with_random(system_random())
    }

    /// A KLAP client whose local seed comes from `random`, so tests can replay the vectors.
    pub fn with_random(random: Random) -> Self {
        Self {
            random,
            session: None,
        }
    }
}

impl Default for Klap {
    fn default() -> Self {
        Self::new()
    }
}

async fn post(url: &str, headers: &[(&str, &str)], body: &[u8]) -> Result<Reply, DriverError> {
    lan_http::post(url, headers, body)
        .await
        .map_err(|e| e.at(url))
}

fn session_cookie(reply: &Reply) -> Result<String, DriverError> {
    reply
        .values("set-cookie")
        .filter_map(|h| h.split(';').next()?.split_once('='))
        .find(|(name, _)| name.trim() == SESSION_COOKIE)
        .map(|(_, value)| format!("{SESSION_COOKIE}={}", value.trim()))
        .ok_or_else(|| response_error(&format!("{SESSION_COOKIE} cookie not found in response")))
}

#[async_trait]
impl Transport for Klap {
    fn name(&self) -> &'static str {
        "klap"
    }

    async fn handshake(
        &mut self,
        ip: &str,
        credentials: &Credentials,
    ) -> Result<Handshake, DriverError> {
        self.session = None;
        let base = format!("http://{ip}/app");
        let auth = KlapCipher::auth_hash(&credentials.username, credentials.password.expose());
        let mut local = [0u8; 16];
        (self.random)(&mut local);

        let reply = post(&format!("{base}/handshake1"), &[], &local).await?;
        if !reply.ok() {
            return Err(match reply.status {
                403 => {
                    tracing::warn!(device = ip, "the meter refused KLAP handshake1 (HTTP 403)");
                    DriverError::Auth
                }
                status => http_error(status, "Handshake1 failed"),
            });
        }
        let cookie = session_cookie(&reply)?;
        if reply.body.len() < 16 {
            return Err(response_error(&format!(
                "Handshake1 response of {} bytes is shorter than its 16-byte seed",
                reply.body.len()
            )));
        }
        let (remote, hash) = reply.body.split_at(16);
        if hash != KlapCipher::handshake1_hash(&local, remote, &auth) {
            tracing::warn!(
                device = ip,
                "the meter's KLAP handshake1 hash does not match the account"
            );
            return Err(DriverError::Auth);
        }

        let payload = KlapCipher::handshake2_payload(&local, remote, &auth);
        let reply = post(
            &format!("{base}/handshake2"),
            &[("cookie", &cookie)],
            &payload,
        )
        .await?;
        if !reply.ok() {
            return Err(http_error(reply.status, "Handshake2 failed"));
        }
        self.session = Some(Session {
            address: ip.to_string(),
            cookie,
            cipher: KlapCipher::new(&local, remote, &auth),
        });
        Ok(Handshake::Established)
    }

    async fn request(&mut self, body: &[u8]) -> Result<Vec<u8>, DriverError> {
        let Some(session) = self.session.as_mut() else {
            return Err(DriverError::Protocol(
                "KLAP session not initialized (login first)".into(),
            ));
        };
        let (seq, payload) = session.cipher.encrypt(body);
        let url = format!("http://{}/app/request?seq={seq}", session.address);
        let reply = post(&url, &[("cookie", &session.cookie)], &payload).await?;
        match reply.status {
            401 | 403 => Err(DriverError::Auth),
            _ if !reply.ok() => Err(http_error(reply.status, "Request failed")),
            _ => session.cipher.decrypt(seq, &reply.body),
        }
    }
}
