//! T011: master key file and password encryption (research.md R8).

mod common;

use std::os::unix::fs::PermissionsExt;

use wattlark_core::{AccountId, Secret};
use wattlark_server::secrets::{KeyError, MasterKey};

#[test]
fn key_file_is_created_owner_only() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sub/master.key");
    let (_, created) = MasterKey::load_or_create(&path).unwrap();
    assert!(created);
    let meta = std::fs::metadata(&path).unwrap();
    assert_eq!(meta.permissions().mode() & 0o777, 0o600);
    assert_eq!(meta.len(), 32);
    let (_, created) = MasterKey::load_or_create(&path).unwrap();
    assert!(!created, "existing key must be reused");
}

#[test]
fn refuses_a_key_readable_by_others() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("master.key");
    MasterKey::load_or_create(&path).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(matches!(
        MasterKey::load_or_create(&path),
        Err(KeyError::Permissions { .. })
    ));
}

#[tokio::test]
async fn server_refuses_to_start_with_a_loose_key() {
    let dir = tempfile::tempdir().unwrap();
    let key = dir.path().join("master.key");
    MasterKey::load_or_create(&key).unwrap();
    std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o640)).unwrap();
    let r = wattlark_server::App::build(wattlark_server::BuildOptions {
        config: common::config_for(dir.path()),
        clock: std::sync::Arc::new(wattlark_server::time::ManualClock::now()),
        registry: wattlark_drivers::DriverRegistry::new(),
        netdiag: std::sync::Arc::new(wattlark_server::netdiag::OsNetDiag::system()),
        writer_window: std::time::Duration::ZERO,
        free_space: std::sync::Arc::new(common::FakeFree::default()),
    })
    .await;
    assert!(r.is_err());
}

#[test]
fn round_trip_and_tamper_checks() {
    let k = MasterKey::from_bytes([7; 32]);
    let pw = Secret::new("plug-password-123".into());
    let sealed = k.encrypt(AccountId(5), &pw);
    assert_eq!(sealed.nonce.len(), 24);
    assert!(
        !sealed.ciphertext.windows(5).any(|w| w == b"plug-"),
        "plaintext visible"
    );
    assert_eq!(
        k.decrypt(AccountId(5), &sealed.ciphertext, &sealed.nonce)
            .unwrap()
            .expose(),
        "plug-password-123"
    );
    // another account id (AAD) fails
    assert!(
        k.decrypt(AccountId(6), &sealed.ciphertext, &sealed.nonce)
            .is_err()
    );
    // a different key fails cleanly
    let other = MasterKey::from_bytes([8; 32]);
    assert!(
        other
            .decrypt(AccountId(5), &sealed.ciphertext, &sealed.nonce)
            .is_err()
    );
    // a bad nonce fails cleanly
    assert!(
        k.decrypt(AccountId(5), &sealed.ciphertext, &[0; 3])
            .is_err()
    );
    // fresh nonce each time
    assert_ne!(k.encrypt(AccountId(5), &pw).nonce, sealed.nonce);
}
