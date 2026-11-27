//! Times on screen are in the shop's zone, labelled with it (005 research R10, FR-014).

use chrono::{DateTime, Duration, NaiveDate, NaiveTime, TimeZone, Utc};
use chrono_tz::Tz;

/// The shop's zone; an unknown name (never stored by the API) falls back to UTC.
pub fn zone(name: &str) -> Tz {
    name.parse().unwrap_or(Tz::UTC)
}

/// `2026-11-27 14:03:05 PST`.
pub fn fmt_in_zone(ms: i64, tz: Tz) -> String {
    match DateTime::<Utc>::from_timestamp_millis(ms) {
        Some(t) => t
            .with_timezone(&tz)
            .format("%Y-%m-%d %H:%M:%S %Z")
            .to_string(),
        None => "—".into(),
    }
}

/// `45 s`, `12 min 5 s`, `3 h 20 min`, `2 d 4 h`.
pub fn duration_text(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    let (d, h, m, sec) = (s / 86_400, s / 3600 % 24, s / 60 % 60, s % 60);
    if d > 0 {
        format!("{d} d {h} h")
    } else if h > 0 {
        format!("{h} h {m} min")
    } else if m > 0 {
        format!("{m} min {sec} s")
    } else {
        format!("{sec} s")
    }
}

/// The first instant of `date` in `tz`. A midnight that falls twice resolves to the earlier
/// instant; one skipped by a DST change resolves to the first valid local time after it.
pub fn local_midnight_ms(date: NaiveDate, tz: Tz) -> i64 {
    let mut t = date.and_time(NaiveTime::MIN);
    for _ in 0..(4 * 60) {
        if let Some(dt) = tz.from_local_datetime(&t).earliest() {
            return dt.timestamp_millis();
        }
        t += Duration::minutes(1);
    }
    // No zone skips four hours; fall back to UTC midnight.
    date.and_time(NaiveTime::MIN).and_utc().timestamp_millis()
}

/// `[from, to]` as local dates (both inclusive) → `[from_ms, to_ms)`.
pub fn local_date_range_ms(
    from: Option<NaiveDate>,
    to: Option<NaiveDate>,
    tz: Tz,
) -> (Option<i64>, Option<i64>) {
    (
        from.map(|d| local_midnight_ms(d, tz)),
        to.and_then(|d| d.succ_opt())
            .map(|d| local_midnight_ms(d, tz)),
    )
}

/// The local date of an instant, for re-filling date inputs.
pub fn local_date(ms: i64, tz: Tz) -> Option<NaiveDate> {
    DateTime::<Utc>::from_timestamp_millis(ms).map(|t| t.with_timezone(&tz).date_naive())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn formats_in_the_shop_zone_with_its_abbreviation() {
        // 2026-01-15 00:00:00 UTC
        let ms = 1_768_435_200_000;
        assert_eq!(
            fmt_in_zone(ms, zone("Asia/Manila")),
            "2026-01-15 08:00:00 PST"
        );
        assert_eq!(
            fmt_in_zone(ms, zone("America/New_York")),
            "2026-01-14 19:00:00 EST"
        );
        assert_eq!(
            fmt_in_zone(ms, zone("Nowhere/Else")),
            "2026-01-15 00:00:00 UTC"
        );
    }

    #[test]
    fn durations_read_as_words() {
        assert_eq!(duration_text(45_000), "45 s");
        assert_eq!(duration_text(725_000), "12 min 5 s");
        assert_eq!(duration_text(12_000_000), "3 h 20 min");
        assert_eq!(duration_text(187_200_000), "2 d 4 h");
        assert_eq!(duration_text(-5), "0 s");
    }

    #[test]
    fn date_range_is_local_midnight_to_next_midnight() {
        let tz = zone("Asia/Manila");
        let (f, t) = local_date_range_ms(Some(date("2026-01-15")), Some(date("2026-01-15")), tz);
        assert_eq!(f, Some(1_768_406_400_000)); // 2026-01-14 16:00 UTC
        assert_eq!(t, Some(1_768_406_400_000 + 86_400_000));
    }

    #[test]
    fn dst_midnights_resolve_to_the_earliest_valid_instant() {
        // America/Havana: clocks go back from 01:00 to 00:00 on 2026-11-01 (00:00 happens
        // twice) and forward from 00:00 to 01:00 on 2026-03-08 (00:00 does not exist).
        let tz = zone("America/Havana");
        let back = local_midnight_ms(date("2026-11-01"), tz);
        let back_t = DateTime::<Utc>::from_timestamp_millis(back).unwrap();
        // The earlier 00:00 is still daylight time, -04:00.
        assert_eq!(back_t.to_rfc3339(), "2026-11-01T04:00:00+00:00");

        let fwd = local_midnight_ms(date("2026-03-08"), tz);
        let local = DateTime::<Utc>::from_timestamp_millis(fwd)
            .unwrap()
            .with_timezone(&tz);
        assert_eq!(local.format("%H:%M").to_string(), "01:00");
    }
}
