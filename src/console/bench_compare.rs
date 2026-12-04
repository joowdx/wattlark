use laravel::config::Section;
use laravel::console::{Console, command};
use laravel::container::Inject;

use crate::actions::bench_comparisons::compare;
use crate::actions::import::last_imported_ms;
use crate::config::Wattlark;
use crate::services::Clock;

/// Compare one plug's last hours on the old server with its first hours on this one (the bench
/// gate, spec 007 US1-AS2). Exits 0 when this server recorded at least as many seconds and every
/// missing second lies in a recorded gap.
#[command("wattlark:bench-compare")]
pub async fn bench_compare(
    /// The plug's id.
    #[arg(long)]
    device: i64,
    /// How long a span to compare, in hours.
    #[arg(long, default_value = "1")]
    hours: f64,
    config: Section<Wattlark>,
    clock: Inject<dyn Clock>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let span_ms = (hours * 3_600_000.0) as i64;
    let imported_ms = last_imported_ms(config.data_dir.as_ref())?;
    let comparison = match compare(device, span_ms, imported_ms, clock.wall_ms()).await? {
        Ok(comparison) => comparison,
        Err(why) => {
            console.error(format!("wattlark:bench-compare: {why}"));
            return Ok(1);
        }
    };

    let (old, new) = (comparison.old, comparison.new);
    console.line(format!(
        "old server: {} s with a reading ({} to {})",
        old.seconds, old.from_ms, old.to_ms
    ));
    console.line(format!(
        "new server: {} s with a reading ({} to {})",
        new.seconds, new.from_ms, new.to_ms
    ));
    console.line(format!(
        "missing outside a gap: {} s",
        comparison.unexplained_seconds()
    ));
    for run in &comparison.unexplained {
        let (from, to) = (*run.start(), *run.end());
        console.line(format!(
            "  +{from} s to +{to} s ({} to {})",
            new.from_ms + from * 1000,
            new.from_ms + (to + 1) * 1000
        ));
    }
    Ok(if comparison.passes() { 0 } else { 1 })
}
