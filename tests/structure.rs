//! Layering rules of constitution VII that a grep can check...

use std::fs;
use std::path::{Path, PathBuf};

fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(rust_files(&path));
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
    out
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn handlers_do_not_query_the_database() {
    for file in rust_files(&root().join("src/http/handlers")) {
        let text = fs::read_to_string(&file).unwrap();
        assert!(
            !text.contains("db::"),
            "{} reaches the database; call an action",
            file.display()
        );
    }
}

#[test]
fn concrete_drivers_are_built_only_in_the_container() {
    for file in rust_files(&root().join("src")) {
        if file.ends_with("src/app.rs") || file.components().any(|c| c.as_os_str() == "support") {
            continue;
        }
        let text = fs::read_to_string(&file).unwrap();
        for concrete in [
            "TplinkDriver",
            "ShellyDriver",
            "FakeDriver",
            "LanScanner",
            "FakeScanner",
        ] {
            assert!(
                !text.contains(concrete),
                "{} names {concrete}; inject the contract",
                file.display()
            );
        }
    }
}

#[test]
fn no_source_file_over_300_lines() {
    for file in rust_files(&root().join("src")) {
        let lines = fs::read_to_string(&file).unwrap().lines().count();
        assert!(
            lines <= 300,
            "{} has {lines} lines; split it",
            file.display()
        );
    }
}

/// Spec 002 research R2 and R4: cycle detection never measures how long a cycle or phase lasts,
/// and never reads the wall clock; it only sees the readings' own timestamps.
#[test]
fn cycle_detection_uses_no_durations_or_wall_clock() {
    let mut files = rust_files(&root().join("src/services/cycles"));
    files.push(root().join("src/services/cycles.rs"));
    let banned = [
        "ended_ms -",
        "- started_ms",
        "phase_ms",
        "cycle_ms",
        "now(",
        "SystemTime",
        "Instant",
    ];
    for file in files {
        let text = fs::read_to_string(&file).unwrap();
        for (n, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or_default();
            for b in banned {
                assert!(
                    !code.contains(b),
                    "{}:{}: `{b}` measures a duration or reads the clock",
                    file.display(),
                    n + 1
                );
            }
        }
    }
}

/// A plain `db::transaction` that reads before it writes fails when another connection writes.
#[test]
fn transactions_go_through_the_shared_helpers() {
    for file in rust_files(&root().join("src")) {
        if file.ends_with("src/support/transaction.rs") {
            continue;
        }
        let text = fs::read_to_string(&file).unwrap();
        assert!(
            !text.contains("db::transaction"),
            "{} opens its own transaction; use support::transaction",
            file.display()
        );
    }
}
