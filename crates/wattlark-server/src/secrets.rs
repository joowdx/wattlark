//! Master key and vendor password encryption (research.md R8, FR-005/FR-006).
//!
//! XChaCha20-Poly1305 with a random 24-byte nonce per encryption and the account id as AAD, so a
//! ciphertext copied to another account row does not decrypt.

use std::fs;
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;

use chacha20poly1305::aead::{Aead, AeadCore, KeyInit, OsRng, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use wattlark_core::AccountId;

pub use wattlark_core::Secret;

#[derive(Debug, thiserror::Error)]
pub enum KeyError {
    #[error(
        "master key {path} has permissions {mode:o}; it must be readable only by its owner (0600)"
    )]
    Permissions { path: String, mode: u32 },
    #[error("master key {path} must be exactly 32 bytes")]
    Length { path: String },
    #[error("master key {path}: {source}")]
    Io {
        path: String,
        source: std::io::Error,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the stored password cannot be decrypted with this master key")]
pub struct DecryptError;

/// The 32-byte master key. No `Debug`.
#[derive(Clone)]
pub struct MasterKey(chacha20poly1305::Key);

/// An encrypted password as stored in `vendor_accounts`.
pub struct Sealed {
    pub ciphertext: Vec<u8>,
    pub nonce: [u8; 24],
}

impl MasterKey {
    /// Loads the key, creating it (mode 0600) on first start. Refuses group/other permissions.
    /// Returns the key and whether it was just created.
    pub fn load_or_create(path: &Path) -> Result<(Self, bool), KeyError> {
        let io = |source| KeyError::Io {
            path: path.display().to_string(),
            source,
        };
        match fs::metadata(path) {
            Ok(meta) => {
                let mode = meta.permissions().mode() & 0o777;
                if mode & 0o077 != 0 {
                    return Err(KeyError::Permissions {
                        path: path.display().to_string(),
                        mode,
                    });
                }
                let bytes = fs::read(path).map_err(io)?;
                if bytes.len() != 32 {
                    return Err(KeyError::Length {
                        path: path.display().to_string(),
                    });
                }
                Ok((Self(*chacha20poly1305::Key::from_slice(&bytes)), false))
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                if let Some(dir) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
                    fs::create_dir_all(dir).map_err(io)?;
                }
                let key = XChaCha20Poly1305::generate_key(&mut OsRng);
                let mut f = fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .mode(0o600)
                    .open(path)
                    .map_err(io)?;
                f.write_all(&key).map_err(io)?;
                f.sync_all().map_err(io)?;
                Ok((Self(key), true))
            }
            Err(e) => Err(io(e)),
        }
    }

    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes.into())
    }

    pub fn encrypt(&self, account: AccountId, password: &Secret) -> Sealed {
        let cipher = XChaCha20Poly1305::new(&self.0);
        let nonce = XChaCha20Poly1305::generate_nonce(&mut OsRng);
        let aad = account.0.to_be_bytes();
        let ciphertext = cipher
            .encrypt(
                &nonce,
                Payload {
                    msg: password.expose().as_bytes(),
                    aad: &aad,
                },
            )
            .expect("XChaCha20-Poly1305 encryption cannot fail for in-memory input");
        Sealed {
            ciphertext,
            nonce: nonce.into(),
        }
    }

    pub fn decrypt(
        &self,
        account: AccountId,
        ciphertext: &[u8],
        nonce: &[u8],
    ) -> Result<Secret, DecryptError> {
        if nonce.len() != 24 {
            return Err(DecryptError);
        }
        let cipher = XChaCha20Poly1305::new(&self.0);
        let aad = account.0.to_be_bytes();
        let plain = cipher
            .decrypt(
                XNonce::from_slice(nonce),
                Payload {
                    msg: ciphertext,
                    aad: &aad,
                },
            )
            .map_err(|_| DecryptError)?;
        String::from_utf8(plain)
            .map(Secret::new)
            .map_err(|_| DecryptError)
    }
}
