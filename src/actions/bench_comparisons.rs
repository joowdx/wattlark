//! The bench gate (spec 007 US1-AS2, contracts/cli.md `wattlark:bench-compare`): one plug's last
//! span recorded by the old server against the new server's first, second by second.

use std::fmt;
use std::ops::RangeInclusive;

use crate::models::{Event, Plug, Reading, ServerRun};

/// One server's span on the plug and how many of its seconds hold a reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub from_ms: i64,
    pub to_ms: i64,
    pub seconds: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comparison {
    pub old: Span,
    pub new: Span,
    /// The new span's seconds with no reading and no gap, counted from its start.
    pub unexplained: Vec<RangeInclusive<i64>>,
}

impl Comparison {
    pub fn unexplained_seconds(&self) -> i64 {
        self.unexplained
            .iter()
            .map(|r| r.end() - r.start() + 1)
            .sum()
    }

    /// At least as many seconds as the old server, and none missing without a gap.
    pub fn passes(&self) -> bool {
        self.new.seconds >= self.old.seconds && self.unexplained.is_empty()
    }
}

/// Why there is nothing to compare yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotReady {
    NoImport,
    NoPlug(i64),
    NoNewRun,
    NoOldReadings,
    NoNewReadings,
    Recording { recorded_ms: i64, span_ms: i64 },
}

impl fmt::Display for NotReady {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoImport => f.write_str(
                "no successful wattlark:import here, so the old server's rows are unknown",
            ),
            Self::NoPlug(id) => write!(f, "no plug {id}"),
            Self::NoNewRun => f.write_str("the new server has not run since the import"),
            Self::NoOldReadings => f.write_str("the old server recorded nothing on this plug"),
            Self::NoNewReadings => f.write_str("the new server has recorded nothing on this plug"),
            Self::Recording {
                recorded_ms,
                span_ms,
            } => write!(
                f,
                "the new server has recorded {} s of the {} s; run this again later",
                recorded_ms / 1000,
                span_ms / 1000
            ),
        }
    }
}

/// Compares `plug`'s last `span_ms` before the first run started after `imported_ms` with the
/// span from that run's first reading on. The spans start at the readings, not at the runs, so
/// neither server is charged for the time before its first poll.
pub async fn compare(
    plug: i64,
    span_ms: i64,
    imported_ms: Option<i64>,
    now_ms: i64,
) -> laravel::Result<Result<Comparison, NotReady>> {
    let Some(imported_ms) = imported_ms else {
        return Ok(Err(NotReady::NoImport));
    };
    if Plug::find(plug).await?.is_none() {
        return Ok(Err(NotReady::NoPlug(plug)));
    }
    let Some(run) = ServerRun::first_from(imported_ms).await? else {
        return Ok(Err(NotReady::NoNewRun));
    };
    let Some(last_old) = Reading::last_before(plug, run.started_ms).await? else {
        return Ok(Err(NotReady::NoOldReadings));
    };
    let Some(first_new) = Reading::first_from(plug, run.started_ms).await? else {
        return Ok(Err(NotReady::NoNewReadings));
    };
    let (old_to, new_from) = (last_old.ts_ms + 1, first_new.ts_ms);
    let new_to = new_from + span_ms;
    if now_ms < new_to {
        let recorded_ms = now_ms - new_from;
        return Ok(Err(NotReady::Recording {
            recorded_ms,
            span_ms,
        }));
    }

    let old_from = old_to - span_ms;
    let old = Reading::between(plug, old_from, old_to).await?;
    let new = Reading::between(plug, new_from, new_to).await?;
    let gaps: Vec<(i64, i64)> = Event::gaps_overlapping(plug, new_from, new_to)
        .await?
        .into_iter()
        .map(|g| (g.started_ms, g.ended_ms.unwrap_or(i64::MAX)))
        .collect();
    let new_seconds = seconds(new_from, new.iter().map(|r| r.ts_ms));
    Ok(Ok(Comparison {
        old: Span {
            from_ms: old_from,
            to_ms: old_to,
            seconds: seconds(old_from, old.iter().map(|r| r.ts_ms)).len(),
        },
        new: Span {
            from_ms: new_from,
            to_ms: new_to,
            seconds: new_seconds.len(),
        },
        unexplained: unexplained(new_from, span_ms / 1000, &new_seconds, &gaps),
    }))
}

/// The seconds, counted from `from_ms`, that hold at least one of `times`.
fn seconds(from_ms: i64, times: impl Iterator<Item = i64>) -> Vec<i64> {
    let mut seconds: Vec<i64> = times.map(|t| (t - from_ms).div_euclid(1000)).collect();
    seconds.dedup();
    seconds
}

/// Runs of seconds in `0..count` from `from_ms` with no reading that overlap no gap `[start, end)`.
fn unexplained(
    from_ms: i64,
    count: i64,
    with_reading: &[i64],
    gaps: &[(i64, i64)],
) -> Vec<RangeInclusive<i64>> {
    let in_gap = |s: i64| {
        let (start, end) = (from_ms + s * 1000, from_ms + (s + 1) * 1000);
        gaps.iter().any(|&(g0, g1)| g0 < end && g1 > start)
    };
    let mut runs: Vec<RangeInclusive<i64>> = Vec::new();
    for s in (0..count).filter(|s| with_reading.binary_search(s).is_err() && !in_gap(*s)) {
        match runs.last_mut() {
            Some(run) if *run.end() == s - 1 => *run = *run.start()..=s,
            _ => runs.push(s..=s),
        }
    }
    runs
}

#[cfg(test)]
mod tests {
    use super::{seconds, unexplained};

    #[test]
    fn readings_count_once_per_second_of_the_span() {
        assert_eq!(
            seconds(1_000, [1_000, 1_400, 1_999, 2_000, 4_500].into_iter()),
            [0, 1, 3]
        );
    }

    #[test]
    fn missing_seconds_inside_a_gap_are_explained_and_the_rest_come_in_runs() {
        let with_reading = [0, 1, 5, 9];
        let gaps = [(10_000 + 2_500, 10_000 + 4_000)];
        assert_eq!(
            unexplained(10_000, 10, &with_reading, &gaps),
            [4..=4, 6..=8]
        );
    }

    #[test]
    fn an_open_gap_explains_everything_after_it_starts() {
        let gaps = [(5_000, i64::MAX)];
        assert_eq!(unexplained(0, 10, &[0, 1], &gaps), vec![2..=4]);
    }
}
