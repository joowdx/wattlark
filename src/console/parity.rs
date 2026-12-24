use std::path::PathBuf;

use laravel::console::{Console, command};

use crate::support::parity::{Coverage, read};

/// List every acceptance ID of specs 001 to 013 with the tests named after it, and fail on any
/// that has none.
#[command("wattlark:parity")]
pub async fn parity(
    /// Folder holding the spec folders.
    #[arg(long, default_value = "specs")]
    specs: PathBuf,
    /// Folder holding the Rust tests.
    #[arg(long, default_value = "tests")]
    tests: PathBuf,
    /// Folder holding the vitest tests.
    #[arg(long, default_value = "resources/js/__tests__")]
    js_tests: PathBuf,
    /// Folder holding the Android app's sources and tests.
    #[arg(long, default_value = "android/app/src")]
    app_tests: PathBuf,
    console: &mut Console,
) -> laravel::Result<u8> {
    let report = match read(&specs, &tests, &js_tests, &app_tests) {
        Ok(report) => report,
        Err(e) => {
            console.error(e.to_string());
            return Ok(1);
        }
    };

    for (id, coverage) in &report.rows {
        let shown = match coverage {
            Coverage::Tests(names) => names.join(", "),
            Coverage::Gate(why) => format!("owner gate: {why}"),
            Coverage::Missing => "MISSING".to_owned(),
        };
        console.line(format!("{id:<12} {shown}"));
    }
    let missing = report.missing();
    console.line(format!(
        "{} IDs: {} mapped, {} owner gates, {} missing",
        report.rows.len(),
        report.count(|c| matches!(c, Coverage::Tests(_))),
        report.count(|c| matches!(c, Coverage::Gate(_))),
        missing.len(),
    ));
    for id in &report.unknown {
        console.warn(format!("tests name {id}, which no spec lists"));
    }
    for id in &report.stale_gates {
        console.warn(format!("an owner gate names {id}, which no spec lists"));
    }
    if missing.is_empty() {
        return Ok(0);
    }
    console.error(format!("missing: {}", missing.join(", ")));
    Ok(1)
}
