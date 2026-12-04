//! f001 T011 (research.md R8): the master key file and vendor password sealing. Same cipher
//! and envelope as the old server, so stored passwords keep working (FR-010, US3-AS3).

use std::os::unix::fs::PermissionsExt;

use app::services::secret_box::{KeyError, Secret, SecretBox};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};

#[test]
fn f001_key_file_is_created_owner_only() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sub/master.key");
    let (_, created) = SecretBox::load_or_create(&path).unwrap();
    assert!(created);
    let meta = std::fs::metadata(&path).unwrap();
    assert_eq!(meta.permissions().mode() & 0o777, 0o600);
    assert_eq!(meta.len(), 32);
    let (_, created) = SecretBox::load_or_create(&path).unwrap();
    assert!(!created, "existing key must be reused");
}

#[test]
fn f001_refuses_a_key_readable_by_others() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("master.key");
    SecretBox::load_or_create(&path).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(matches!(
        SecretBox::load_or_create(&path),
        Err(KeyError::Permissions { .. })
    ));
}

#[test]
fn f001_refuses_a_key_of_the_wrong_length() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("master.key");
    std::fs::write(&path, [1; 16]).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
    assert!(matches!(
        SecretBox::load_or_create(&path),
        Err(KeyError::Length { .. })
    ));
}

#[test]
fn f001_round_trip_and_tamper_checks() {
    let k = SecretBox::from_bytes([7; 32]);
    let pw = Secret::new("plug-password-123".into());
    let sealed = k.seal(5, &pw);
    assert_eq!(sealed.nonce.len(), 24);
    assert!(
        !sealed.ciphertext.windows(5).any(|w| w == b"plug-"),
        "plaintext visible"
    );
    assert_eq!(
        k.open(5, &sealed.ciphertext, &sealed.nonce)
            .unwrap()
            .expose(),
        "plug-password-123"
    );
    assert!(
        k.open(6, &sealed.ciphertext, &sealed.nonce).is_err(),
        "another account (AAD) opened it"
    );
    let other = SecretBox::from_bytes([8; 32]);
    assert!(other.open(5, &sealed.ciphertext, &sealed.nonce).is_err());
    assert!(k.open(5, &sealed.ciphertext, &[0; 3]).is_err());
    assert_ne!(k.seal(5, &pw).nonce, sealed.nonce, "nonce reused");
}

/// A password sealed the way the old server sealed it (XChaCha20-Poly1305, 24-byte nonce,
/// account id big-endian as AAD) opens unchanged.
#[test]
fn f001_opens_what_the_old_server_sealed() {
    let key = [9; 32];
    let nonce = [3; 24];
    let ct = XChaCha20Poly1305::new(&key.into())
        .encrypt(
            XNonce::from_slice(&nonce),
            Payload {
                msg: b"old-pw",
                aad: &42_i64.to_be_bytes(),
            },
        )
        .unwrap();
    assert_eq!(
        SecretBox::from_bytes(key)
            .open(42, &ct, &nonce)
            .unwrap()
            .expose(),
        "old-pw"
    );
}
