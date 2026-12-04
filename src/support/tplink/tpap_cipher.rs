//! The TPAP session cipher: AES-128-CCM with a 16-byte tag, keyed from the SPAKE2+ shared key.

use aes::Aes128;
use ccm::Ccm;
use ccm::aead::{Aead, KeyInit};
use ccm::consts::{U12, U16};

use super::crypto::hkdf_sha256;
use crate::services::DriverError;

type Aes128Ccm = Ccm<Aes128, U16, U12>;

const TAG: usize = 16;

pub struct TpapCipher {
    key: [u8; 16],
    base_nonce: [u8; 12],
    seq: i32,
}

impl TpapCipher {
    pub fn new(shared_key: &[u8], start_seq: i32) -> Self {
        let derive = |what: &str, len| {
            hkdf_sha256(
                shared_key,
                format!("tp-kdf-salt-aes128-{what}").as_bytes(),
                format!("tp-kdf-info-aes128-{what}").as_bytes(),
                len,
            )
        };
        Self {
            key: derive("key", 16).try_into().unwrap(),
            base_nonce: derive("iv", 12).try_into().unwrap(),
            seq: start_seq,
        }
    }

    pub fn key(&self) -> &[u8; 16] {
        &self.key
    }

    pub fn base_nonce(&self) -> &[u8; 12] {
        &self.base_nonce
    }

    pub fn seq(&self) -> i32 {
        self.seq
    }

    pub fn nonce(&self, seq: i32) -> [u8; 12] {
        let mut nonce = self.base_nonce;
        nonce[8..].copy_from_slice(&seq.to_be_bytes());
        nonce
    }

    /// Encrypts `plain` under the current sequence number, then advances it.
    pub fn encrypt(&mut self, plain: &[u8]) -> Vec<u8> {
        let body = self.encrypt_at(self.seq, plain);
        self.seq = self.seq.wrapping_add(1);
        body
    }

    pub fn encrypt_at(&self, seq: i32, plain: &[u8]) -> Vec<u8> {
        let sealed = self
            .aead()
            .encrypt(&self.nonce(seq).into(), plain)
            .expect("CCM takes messages this short");
        [&seq.to_be_bytes()[..], &sealed].concat()
    }

    pub fn decrypt(&self, seq: i32, body: &[u8]) -> Result<Vec<u8>, DriverError> {
        let other = |m: String| DriverError::Protocol(m);
        if body.len() < 4 + TAG {
            return Err(other(format!(
                "Response of {} bytes is shorter than its 4-byte sequence number and {TAG}-byte tag",
                body.len()
            )));
        }
        let body_seq = i32::from_be_bytes(body[..4].try_into().unwrap());
        if body_seq != seq {
            return Err(other(format!(
                "Response has the sequence number {body_seq}, but the request has {seq}"
            )));
        }
        let plain = self
            .aead()
            .decrypt(&self.nonce(seq).into(), &body[4..])
            .map_err(|_| other("Decryption error: Error".into()))?;
        if std::str::from_utf8(&plain).is_err() {
            return Err(other("invalid utf-8 sequence in decrypted response".into()));
        }
        Ok(plain)
    }

    fn aead(&self) -> Aes128Ccm {
        Aes128Ccm::new(&self.key.into())
    }
}
