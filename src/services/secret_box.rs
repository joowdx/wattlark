//! The master key and vendor password sealing (research.md R8, FR-006, FR-010).
//!
//! XChaCha20-Poly1305 with a random 24-byte nonce per seal and the account id as AAD, so a
//! ciphertext copied to another account row does not open. Same envelope as the old server.

use laravel::str::Uuid;
use std::fs;
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;

use chacha20poly1305::aead::{Aead, AeadCore, KeyInit, OsRng, Payload};
use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};

/// A password held in memory. It has no `Debug`, `Display` or `Serialize`, so it cannot end up
/// in a log line or a response by accident.
///
/// ```compile_fail
/// let s = app::services::secret_box::Secret::new("hunter2hunter2".into());
/// println!("{:?}", s);
/// ```
#[derive(Clone)]
pub struct Secret(String);

impl Secret {
    pub fn new(value: String) -> Self {
        Self(value)
    }

    /// The only way to read the value, so call sites are easy to find.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl<'de> serde::Deserialize<'de> for Secret {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d).map(Secret)
    }
}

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
#[error("the stored password cannot be opened with this master key")]
pub struct OpenError;

/// An encrypted password as stored in `vendor_accounts`.
pub struct Sealed {
    pub ciphertext: Vec<u8>,
    pub nonce: [u8; 24],
}

/// Holds the 32-byte master key. No `Debug`.
#[derive(Clone)]
pub struct SecretBox(Key);

impl SecretBox {
    /// Loads the key, creating it (mode 0600) on first start, and refuses a key that group or
    /// others can read. Returns whether it was just created.
    pub fn load_or_create(path: &Path) -> Result<(Self, bool), KeyError> {
        let shown = || path.display().to_string();
        let io = |source| KeyError::Io {
            path: shown(),
            source,
        };
        match fs::metadata(path) {
            Ok(meta) => {
                let mode = meta.permissions().mode() & 0o777;
                if mode & 0o077 != 0 {
                    return Err(KeyError::Permissions {
                        path: shown(),
                        mode,
                    });
                }
                let bytes = fs::read(path).map_err(io)?;
                let key: [u8; 32] = bytes
                    .try_into()
                    .map_err(|_| KeyError::Length { path: shown() })?;
                Ok((Self::from_bytes(key), false))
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

    pub fn seal(&self, account_id: Uuid, password: &Secret) -> Sealed {
        let nonce = XChaCha20Poly1305::generate_nonce(&mut OsRng);
        let payload = Payload {
            msg: password.expose().as_bytes(),
            aad: account_id.as_bytes(),
        };
        let ciphertext = XChaCha20Poly1305::new(&self.0)
            .encrypt(&nonce, payload)
            .expect("XChaCha20-Poly1305 sealing cannot fail for in-memory input");
        Sealed {
            ciphertext,
            nonce: nonce.into(),
        }
    }

    pub fn open(
        &self,
        account_id: Uuid,
        ciphertext: &[u8],
        nonce: &[u8],
    ) -> Result<Secret, OpenError> {
        if nonce.len() != 24 {
            return Err(OpenError);
        }
        let payload = Payload {
            msg: ciphertext,
            aad: account_id.as_bytes(),
        };
        let plain = XChaCha20Poly1305::new(&self.0)
            .decrypt(XNonce::from_slice(nonce), payload)
            .map_err(|_| OpenError)?;
        String::from_utf8(plain).map(Secret).map_err(|_| OpenError)
    }
}
