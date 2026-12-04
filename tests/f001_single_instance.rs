//! f001 T013 (FR-019): only one server may use a database.

use std::process::Command;

use app::support::instance_lock::{InstanceLock, LockError};

#[test]
fn f001_second_lock_on_the_same_file_fails() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("wattlark.lock");
    let _held = InstanceLock::acquire(&path).unwrap();
    assert!(matches!(
        InstanceLock::acquire(&path),
        Err(LockError::Held(_))
    ));
}

#[test]
fn f001_lock_is_released_when_dropped() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("wattlark.lock");
    drop(InstanceLock::acquire(&path).unwrap());
    InstanceLock::acquire(&path).unwrap();
}

#[test]
fn f001_second_server_process_exits_with_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let lock = dir.path().join("wattlark.lock");
    let _held = InstanceLock::acquire(&lock).unwrap();
    let db = dir.path().join("wattlark.db");
    let out = Command::new(env!("CARGO_BIN_EXE_wattlark"))
        .args(["serve", "--port", "0"])
        .env(
            "DATABASE_URL",
            format!("sqlite://{}?mode=rwc", db.display()),
        )
        .env("WATTLARK_KEY", dir.path().join("master.key"))
        .env("WATTLARK_LOCK", &lock)
        .output()
        .unwrap();
    assert!(!out.status.success());
    let all = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(all.contains("another wattlark server"), "output: {all}");
}
