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
            "TplinkFinder",
            "ShellyFinder",
            "FakeFinder",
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

/// Another maker is one more driver and one more finder: what is common knows no maker by name
/// (022 FR-015, FR-025). Comments may give an example, and the tests need one.
#[test]
fn f022_fr015_a_makers_name_stands_only_with_its_driver() {
    let names = ["tapo", "shelly", "tplink", "tp-link"];
    let allowed = [
        "src/support/tplink",
        "src/support/shelly",
        "src/support/mod.rs",
        "src/app.rs",
        "src/actions/rebuild/old_names.rs",
        "src/config/wattlark.rs",
        "src/support/parity",
    ];
    let mut files = rust_files(&root().join("src"));
    files.extend(script_files(&root().join("resources/js")));
    assert!(
        files
            .iter()
            .any(|f| f.extension().is_some_and(|e| e == "tsx"))
    );
    let mut found = Vec::new();
    for file in files {
        let path = file.strip_prefix(root()).unwrap();
        if allowed.iter().any(|a| path.starts_with(a)) {
            continue;
        }
        let text = fs::read_to_string(&file).unwrap();
        for (i, line) in text.lines().enumerate() {
            let line = line.trim_start();
            let comment = ["//", "/*", "* ", "{/*"]
                .iter()
                .any(|c| line.starts_with(c));
            if !comment && names.iter().any(|n| line.to_lowercase().contains(n)) {
                found.push(format!("{}:{}: {line}", path.display(), i + 1));
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

fn script_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() && !path.ends_with("__tests__") {
            out.extend(script_files(&path));
        } else if path.extension().is_some_and(|e| e == "ts" || e == "tsx") {
            out.push(path);
        }
    }
    out
}

/// A file that neither program names would never run.
#[test]
fn every_test_file_is_part_of_a_test_program() {
    let tests = root().join("tests");
    let programs = ["all", "browser"]
        .map(|name| fs::read_to_string(tests.join(name).with_extension("rs")).unwrap());
    for entry in fs::read_dir(&tests).unwrap().flatten() {
        let path = entry.path();
        let name = path.file_stem().unwrap().to_str().unwrap();
        let is_file = path.extension().is_some_and(|e| e == "rs");
        let is_tests = is_file && !["all", "browser"].contains(&name);
        if is_tests || path.join("main.rs").exists() {
            let line = format!("mod {name};");
            assert!(
                programs.iter().any(|p| p.lines().any(|l| l == line)),
                "tests/all.rs or tests/browser.rs needs `{line}`"
            );
        }
    }
}
