//! T013: only one server may use a data directory (FR-019).

mod common;

use std::process::Command;

use wattlark_server::config::{ConfigError, InstanceLock};

#[test]
fn second_lock_on_the_same_dir_fails() {
    let dir = tempfile::tempdir().unwrap();
    let _held = InstanceLock::acquire(dir.path()).unwrap();
    assert!(matches!(
        InstanceLock::acquire(dir.path()),
        Err(ConfigError::Locked(..))
    ));
}

#[test]
fn lock_is_released_when_dropped() {
    let dir = tempfile::tempdir().unwrap();
    drop(InstanceLock::acquire(dir.path()).unwrap());
    InstanceLock::acquire(dir.path()).unwrap();
}

#[test]
fn second_server_process_exits_with_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let _held = InstanceLock::acquire(dir.path()).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_wattlark-server"))
        .env("WATTLARK_DB", dir.path().join("wattlark.db"))
        .env("WATTLARK_KEY", dir.path().join("master.key"))
        .env("WATTLARK_BIND", "127.0.0.1:0")
        .output()
        .unwrap();
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("another wattlark server"), "stderr: {err}");
}
