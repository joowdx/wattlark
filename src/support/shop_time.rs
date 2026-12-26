//! A shop's calendar days as stored instants (005 AS4-2) and the zones a shop may be in.

use laravel::time::{Timestamp, ToSpan, civil::Date, civil::DateTime, tz};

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

/// The first instant of the day `now_ms` falls on in `zone`.
pub fn day_start_ms(now_ms: i64, zone: &str) -> laravel::Result<i64> {
    let now = laravel::time::Timestamp::from_millisecond(now_ms)?;
    local_midnight_ms(now.in_tz(zone)?.date(), zone)
}

/// The day `ms` falls on in `zone`.
pub fn day_of(ms: i64, zone: &str) -> laravel::Result<Date> {
    Ok(Timestamp::from_millisecond(ms)?.in_tz(zone)?.date())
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

/// A local date-time typed as `YYYY-MM-DDTHH:MM` or `YYYY-MM-DDTHH:MM:SS`, as an instant in
/// `zone` (008 R1). A time the zone repeats is its first instant; one it skips, the later.
pub fn local_ms(text: &str, zone: &str) -> Option<i64> {
    let shaped = matches!(text.len(), 16 | 19)
        && text.char_indices().all(|(i, c)| match i {
            4 | 7 => c == '-',
            10 => c == 'T',
            13 | 16 => c == ':',
            _ => c.is_ascii_digit(),
        });
    let civil: DateTime = shaped.then(|| text.parse().ok()).flatten()?;
    Some(civil.in_tz(zone).ok()?.timestamp().as_millisecond())
}

/// `ms` as `YYYY-MM-DDTHH:MM:SS` in `zone`, the shape [`local_ms`] reads.
pub fn local_text(ms: i64, zone: &str) -> laravel::Result<String> {
    let at = Timestamp::from_millisecond(ms)?.in_tz(zone)?;
    Ok(at.datetime().strftime("%Y-%m-%dT%H:%M:%S").to_string())
}

/// `ms` moved by `days` calendar days in `zone`, keeping the local time of day.
pub fn add_days(ms: i64, days: i64, zone: &str) -> laravel::Result<i64> {
    let at = Timestamp::from_millisecond(ms)?.in_tz(zone)?;
    Ok(at.checked_add(days.days())?.timestamp().as_millisecond())
}

/// The shop's day at `ms`.
pub fn today(ms: i64, zone: &str) -> laravel::Result<Date> {
    Ok(Timestamp::from_millisecond(ms)?.in_tz(zone)?.date())
}

/// `ms` as the shop's clock time, `2:05 PM`, with the day before it when it is not `now_ms`'s
/// day: `Dec 3, 2:05 PM`.
pub fn clock_text(ms: i64, now_ms: i64, zone: &str) -> laravel::Result<String> {
    let at = Timestamp::from_millisecond(ms)?.in_tz(zone)?;
    let today = Timestamp::from_millisecond(now_ms)?.in_tz(zone)?;
    let time = at.strftime("%-I:%M %p").to_string();
    if at.date() == today.date() {
        Ok(time)
    } else {
        Ok(format!("{}, {time}", at.strftime("%b %-d")))
    }
}
