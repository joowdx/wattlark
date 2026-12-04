use std::path::PathBuf;

use laravel::config::Section;
use laravel::console::{Console, command};
use laravel::container::Inject;

use crate::actions::import::{Chain, Outcome, Request, run};
use crate::config::Wattlark;
use crate::services::storage::StorageMonitor;

/// Copy an old server's database into this server's database, verified, leaving the source
/// untouched.
#[command("wattlark:import")]
pub async fn import(
    /// The old server's database file.
    source: PathBuf,
    config: Section<Wattlark>,
    storage: Inject<StorageMonitor>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let request = Request {
        source,
        data_dir: config.data_dir.clone().into(),
        key_path: config.key_path.clone().into(),
        lock_path: config.lock_path.clone().into(),
    };
    let done = run(&request, &storage).await?;
    if let Outcome::Refused(why, message) = &done.outcome {
        console.error(format!("wattlark-import: {message}"));
        return Ok(why.exit_code());
    }

    let report = &done.report;
    let width = report.tables.keys().map(String::len).max().unwrap_or(0);
    for (table, check) in &report.tables {
        let rows = check.rows_target.unwrap_or_default();
        let sha = check.sha256_target.as_deref().unwrap_or_default();
        console.line(format!("{table:<width$} {rows:>9} rows  sha256 {sha}"));
    }
    let length = |chain: Option<Chain>| chain.map_or(0, |c| c.length);
    let (before, after) = (length(report.chain_before), length(report.chain_after));
    console.line(format!(
        "audit chain: {before} entries before, {after} after, verified"
    ));
    console.line(format!("imported {} into {}", report.source, report.target));
    console.line(format!("report: {}", done.report_path.display()));
    Ok(0)
}
