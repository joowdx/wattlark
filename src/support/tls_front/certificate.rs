//! The front's self-signed certificate (010 research R2): made once into `<data>/tls/`, then reused
//! so the pin the phones hold never changes. The pin is SHA-256 of the SubjectPublicKeyInfo, so
//! only the key decides it.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;
use std::sync::{Arc, Mutex};

use rcgen::{CertificateParams, DistinguishedName, DnType, KeyPair, PKCS_ECDSA_P256_SHA256};
use rcgen::{PublicKeyData, date_time_ymd};
use sha2::{Digest, Sha256};
use tokio_rustls::rustls::ServerConfig;
use tokio_rustls::rustls::crypto::ring;
use tokio_rustls::rustls::pki_types::pem::PemObject;
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer};

pub struct Identity {
    cert_pem: String,
    key_pem: String,
    fingerprint: String,
}

impl Identity {
    /// Loads `<dir>/cert.pem` and `<dir>/key.pem`, making both on first start. A key that group
    /// or others can read is refused, as with the master key.
    pub fn load_or_create(dir: &Path) -> io::Result<Self> {
        static CREATING: Mutex<()> = Mutex::new(());
        let (cert_path, key_path) = (dir.join("cert.pem"), dir.join("key.pem"));
        // The key is written last, so a key on disk always has its certificate beside it.
        {
            let _one_at_a_time = CREATING.lock().unwrap_or_else(|e| e.into_inner());
            if !key_path.exists() {
                create(dir, &cert_path, &key_path)?;
            }
        }
        let mode = fs::metadata(&key_path)?.permissions().mode() & 0o777;
        if mode & 0o077 != 0 {
            return Err(io::Error::other(format!(
                "{} is readable by others (mode {mode:o}); chmod 600 it",
                key_path.display()
            )));
        }
        let key_pem = fs::read_to_string(&key_path)?;
        let key = KeyPair::from_pem(&key_pem).map_err(io::Error::other)?;
        Ok(Self {
            cert_pem: fs::read_to_string(&cert_path)?,
            fingerprint: hex::encode(Sha256::digest(key.subject_public_key_info())),
            key_pem,
        })
    }

    /// Lower-case hex SHA-256 of the public key, the pin the app checks on every connection.
    pub fn fingerprint(&self) -> &str {
        &self.fingerprint
    }

    pub fn server_config(&self) -> io::Result<Arc<ServerConfig>> {
        let cert =
            CertificateDer::from_pem_slice(self.cert_pem.as_bytes()).map_err(io::Error::other)?;
        let key =
            PrivateKeyDer::from_pem_slice(self.key_pem.as_bytes()).map_err(io::Error::other)?;
        let config = ServerConfig::builder_with_provider(Arc::new(ring::default_provider()))
            .with_safe_default_protocol_versions()
            .map_err(io::Error::other)?
            .with_no_client_auth()
            .with_single_cert(vec![cert], key)
            .map_err(io::Error::other)?;
        Ok(Arc::new(config))
    }
}

fn create(dir: &Path, cert_path: &Path, key_path: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).map_err(io::Error::other)?;
    let mut params =
        CertificateParams::new(vec!["wattlark".to_owned()]).map_err(io::Error::other)?;
    let mut name = DistinguishedName::new();
    name.push(DnType::CommonName, "Wattlark shop server");
    params.distinguished_name = name;
    params.not_before = date_time_ymd(2026, 1, 1);
    params.not_after = date_time_ymd(2036, 1, 1);
    let cert = params.self_signed(&key).map_err(io::Error::other)?;
    let _ = fs::remove_file(cert_path);
    write(cert_path, &cert.pem(), 0o644)?;
    write(key_path, &key.serialize_pem(), 0o600)
}

fn write(path: &Path, contents: &str, mode: u32) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(mode)
        .open(path)?;
    file.write_all(contents.as_bytes())?;
    file.sync_all()
}
