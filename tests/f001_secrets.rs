//! f001 T011 (research.md R8): the master key file and vendor password sealing
//! (XChaCha20-Poly1305, 24-byte nonce, the account's UUID bytes as AAD; FR-010, US3-AS3).

use std::os::unix::fs::PermissionsExt;

use app::services::secret_box::{KeyError, Secret, SecretBox};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use laravel::str::{Uuid, uuid7};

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
    let pw = Secret::new("meter-password-123".into());
    let (five, six) = (uuid7(), uuid7());
    let sealed = k.seal(five, &pw);
    assert_eq!(sealed.nonce.len(), 24);
    assert!(
        !sealed.ciphertext.windows(5).any(|w| w == b"meter-"),
        "plaintext visible"
    );
    assert_eq!(
        k.open(five, &sealed.ciphertext, &sealed.nonce)
            .unwrap()
            .expose(),
        "meter-password-123"
    );
    assert!(
        k.open(six, &sealed.ciphertext, &sealed.nonce).is_err(),
        "another account (AAD) opened it"
    );
    let other = SecretBox::from_bytes([8; 32]);
    assert!(other.open(five, &sealed.ciphertext, &sealed.nonce).is_err());
    assert!(k.open(five, &sealed.ciphertext, &[0; 3]).is_err());
    assert_ne!(k.seal(five, &pw).nonce, sealed.nonce, "nonce reused");
}

/// The envelope is plain XChaCha20-Poly1305 with the account's UUID bytes as AAD.
#[test]
fn f001_opens_an_envelope_sealed_with_the_account_uuid_as_aad() {
    let key = [9; 32];
    let nonce = [3; 24];
    let account: Uuid = "0190a1b2-c3d4-7e5f-8a6b-7c8d9e0f1a2b".parse().unwrap();
    let ct = XChaCha20Poly1305::new(&key.into())
        .encrypt(
            XNonce::from_slice(&nonce),
            Payload {
                msg: b"a-pw",
                aad: account.as_bytes(),
            },
        )
        .unwrap();
    assert_eq!(
        SecretBox::from_bytes(key)
            .open(account, &ct, &nonce)
            .unwrap()
            .expose(),
        "a-pw"
    );
}

#[test]
fn f001_server_refuses_to_start_with_a_loose_key() {
    let dir = tempfile::tempdir().unwrap();
    let key = dir.path().join("master.key");
    SecretBox::load_or_create(&key).unwrap();
    std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o640)).unwrap();
    let db = dir.path().join("wattlark.db");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wattlark"))
        .args(["serve", "--port", "0"])
        .env(
            "DATABASE_URL",
            format!("sqlite://{}?mode=rwc", db.display()),
        )
        .env("WATTLARK_KEY", &key)
        .env("WATTLARK_LOCK", dir.path().join("wattlark.lock"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let all = String::from_utf8_lossy(&out.stderr) + String::from_utf8_lossy(&out.stdout);
    assert!(all.contains(&key.display().to_string()), "output: {all}");
    assert!(all.contains("0600"), "output: {all}");
}

#[test]
fn f001_the_bench_key_loads() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bench.key");
    std::fs::copy("tests/fixtures/bench.key", &path).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
    let (_, created) = SecretBox::load_or_create(&path).unwrap();
    assert!(!created);
}
