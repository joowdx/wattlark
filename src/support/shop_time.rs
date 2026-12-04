//! A shop's calendar days as stored instants (005 AS4-2) and the zones a shop may be in.

use laravel::time::{civil::Date, tz};

/// The regions of the IANA zones a shop may pick, as PHP's `DateTimeZone::listIdentifiers()`
/// offers them; the database's other names are old aliases.
const REGIONS: [&str; 10] = [
    "Africa/",
    "America/",
    "Antarctica/",
    "Arctic/",
    "Asia/",
    "Atlantic/",
    "Australia/",
    "Europe/",
    "Indian/",
    "Pacific/",
];

/// Every zone name a shop may be in, sorted, `UTC` included.
pub fn zones() -> Vec<String> {
    let mut zones: Vec<String> = tz::db()
        .available()
        .map(|name| name.to_string())
        .filter(|name| REGIONS.iter().any(|r| name.starts_with(r)))
        .chain(std::iter::once("UTC".to_owned()))
        .collect();
    zones.sort_unstable();
    zones.dedup();
    zones
}

/// A date typed as `YYYY-MM-DD`, if it is one on the calendar.
pub fn date(text: &str) -> Option<Date> {
    let shaped = text.len() == 10
        && text.char_indices().all(|(i, c)| match i {
            4 | 7 => c == '-',
            _ => c.is_ascii_digit(),
        });
    shaped.then(|| text.parse().ok()).flatten()
}

/// The first instant of `day` in `zone`, in epoch ms. A day whose midnight the zone skips
/// starts when its clocks resume.
pub fn local_midnight_ms(day: Date, zone: &str) -> laravel::Result<i64> {
    Ok(day
        .in_tz(zone)?
        .start_of_day()?
        .timestamp()
        .as_millisecond())
}

/// `[from's first instant, the first instant after to)` in `zone`; a missing end is open.
pub fn local_range_ms(
    from: Option<Date>,
    to: Option<Date>,
    zone: &str,
) -> laravel::Result<(Option<i64>, Option<i64>)> {
    let from_ms = from.map(|d| local_midnight_ms(d, zone)).transpose()?;
    let to_ms = match to {
        Some(d) => Some(local_midnight_ms(d.tomorrow()?, zone)?),
        None => None,
    };
    Ok((from_ms, to_ms))
}
