//! Synthetic streams built only from fixture slices (research R2, R10). Each generator returns
//! the stream and the cycles it should hold, shifted by its offsets.

use app::models::WasherParams;
use app::services::cycles::Sample;
use app::services::cycles::strokes::{Stroke, StrokeBuilder, StrokeKind};

use super::{GAP_MS, Mark, POLL_MS, Recording};

#[derive(Clone, Debug)]
pub struct Case {
    pub name: String,
    pub samples: Vec<Sample>,
    pub marks: Vec<Mark>,
}

fn stem(rec: &Recording) -> String {
    rec.file.trim_end_matches(".csv").replace('-', "")
}

/// The whole recording.
pub fn whole(rec: &Recording) -> Case {
    Case {
        name: stem(rec),
        samples: rec.samples.clone(),
        marks: rec.marks.clone(),
    }
}

/// One case per marked cycle, each cut halfway into the standby on either side.
pub fn cycles_of(rec: &Recording) -> Vec<Case> {
    let n = rec.marks.len();
    (0..n)
        .map(|i| {
            let m = rec.marks[i];
            let from = match i {
                0 => i64::MIN,
                _ => (rec.marks[i - 1].end_ms + m.start_ms) / 2,
            };
            let to = match i + 1 {
                j if j == n => i64::MAX,
                j => (m.end_ms + rec.marks[j].start_ms) / 2,
            };
            Case {
                name: if n == 1 {
                    stem(rec)
                } else {
                    format!("{}_{}", stem(rec), i + 1)
                },
                samples: rec
                    .samples
                    .iter()
                    .filter(|s| s.ts_ms > from && s.ts_ms <= to)
                    .copied()
                    .collect(),
                marks: vec![m],
            }
        })
        .collect()
}

impl Case {
    fn index_of(&self, ts_ms: i64) -> usize {
        self.samples
            .iter()
            .position(|s| s.ts_ms == ts_ms)
            .unwrap_or_else(|| panic!("{}: no reading at {ts_ms}", self.name))
    }

    /// The machine's own standby: the readings before the first marked activity, or else the
    /// last reading, after the run has wound down.
    fn standby(&self) -> Vec<f64> {
        let start = self.marks.first().map_or(i64::MAX, |m| m.start_ms);
        let lead: Vec<f64> = self
            .samples
            .iter()
            .take_while(|s| s.ts_ms < start)
            .map(|s| s.power_w)
            .collect();
        if !lead.is_empty() {
            return lead;
        }
        let last = self.samples.last().filter(|s| s.ts_ms > start);
        vec![last.expect("readings after the cycle").power_w]
    }

    /// Rebuilds a stream from source indices; each sample keeps its original interval.
    fn rebuild(&self, name: String, origins: &[usize]) -> Self {
        let src = &self.samples;
        let mut samples: Vec<Sample> = Vec::with_capacity(origins.len());
        for &o in origins {
            let ts_ms = match samples.last() {
                None => src[o].ts_ms,
                Some(prev) if o == 0 => prev.ts_ms + POLL_MS,
                Some(prev) => prev.ts_ms + (src[o].ts_ms - src[o - 1].ts_ms),
            };
            samples.push(Sample {
                ts_ms,
                power_w: src[o].power_w,
            });
        }
        let first = |i: usize| origins.iter().position(|&o| o == i);
        let last = |i: usize| origins.iter().rposition(|&o| o == i);
        let marks = self
            .marks
            .iter()
            .map(|m| {
                let (s, e) = (self.index_of(m.start_ms), self.index_of(m.end_ms));
                let s = first(s).unwrap_or_else(|| panic!("{name}: cycle start dropped"));
                let e = last(e).unwrap_or_else(|| panic!("{name}: cycle end dropped"));
                Mark {
                    start_ms: samples[s].ts_ms,
                    end_ms: samples[e].ts_ms,
                    tolerance_ms: m.tolerance_ms,
                }
            })
            .collect();
        Self {
            name,
            samples,
            marks,
        }
    }
}

/// Strokes of a stream with the indices of their first and last motor readings.
pub fn strokes(samples: &[Sample], p: &WasherParams) -> Vec<(Stroke, usize, usize)> {
    let mut b = StrokeBuilder::new(p);
    let mut found = Vec::new();
    let mut prev: Option<i64> = None;
    for s in samples {
        let after_gap = prev.is_some_and(|t| s.ts_ms - t > GAP_MS);
        found.extend(b.feed(s.ts_ms, s.power_w, after_gap));
        prev = Some(s.ts_ms);
    }
    found.extend(b.flush());
    let at = |ts: i64| samples.partition_point(|s| s.ts_ms < ts);
    found
        .into_iter()
        .map(|k| (k, at(k.start_ms), at(k.end_ms)))
        .collect()
}

/// `n` items scaled by `factor`: indices into them, each repeated or skipped evenly. At least one
/// is kept, and the last one always ends the list.
fn scale(n: usize, factor: f64) -> Vec<usize> {
    let m = ((n as f64 * factor).round() as usize).max(1);
    let mut picks: Vec<usize> = (0..m)
        .map(|k| ((k as f64 / factor) as usize).min(n - 1))
        .collect();
    picks[m - 1] = n - 1;
    picks
}

/// Phases made shorter or longer by `factor`: whole tumbles repeated or removed, spin interiors
/// repeated or thinned. Bumps and the ending after the final spin are the machine's own, never a
/// mode's, so they are never touched; every reading keeps its own interval.
pub fn stretch_phases(c: &Case, p: &WasherParams, factor: f64) -> Case {
    let strokes = strokes(&c.samples, p);
    let ending = strokes
        .iter()
        .rposition(|s| s.0.kind == StrokeKind::Spin)
        .map_or(strokes.len(), |i| i + 1);
    let mut origins: Vec<usize> = (0..strokes.first().map_or(c.samples.len(), |s| s.1)).collect();
    let segment = |i: usize| {
        let end = strokes.get(i + 1).map_or(c.samples.len(), |s| s.1);
        strokes[i].1..end
    };
    let mut i = 0;
    while i < strokes.len() {
        match strokes[i].0.kind {
            _ if i >= ending => {
                origins.extend(segment(i));
                i += 1;
            }
            StrokeKind::Bump => {
                origins.extend(segment(i));
                i += 1;
            }
            StrokeKind::Spin => {
                let (s, e) = (strokes[i].1, strokes[i].2);
                origins.push(s);
                if e > s + 1 {
                    origins.extend(scale(e - s - 1, factor).into_iter().map(|k| s + 1 + k));
                }
                origins.extend(e..segment(i).end);
                i += 1;
            }
            StrokeKind::Tumble => {
                let run = (i..ending)
                    .take_while(|&j| strokes[j].0.kind == StrokeKind::Tumble)
                    .count();
                for k in scale(run, factor) {
                    origins.extend(segment(i + k));
                }
                i += run;
            }
        }
    }
    let name = format!("{}_{}x", c.name, factor.to_string().replace('.', "_"));
    c.rebuild(name, &origins)
}

/// `a` up to its last cycle's end, `standby_ms` of `a`'s own standby, then `b` from its first
/// cycle's start.
pub fn splice(a: &Case, b: &Case, standby_ms: i64) -> Case {
    let a_end = a.marks.last().expect("a has a cycle").end_ms;
    let b_start = b.marks.first().expect("b has a cycle").start_ms;
    let next = a_end + standby_ms.max(POLL_MS);
    let standby = a.standby();
    let mut samples: Vec<Sample> = a
        .samples
        .iter()
        .filter(|s| s.ts_ms <= a_end)
        .copied()
        .collect();
    samples.extend(
        (1..)
            .map(|k| a_end + k * POLL_MS)
            .take_while(|&ts| ts < next)
            .zip(standby.iter().cycle())
            .map(|(ts_ms, &power_w)| Sample { ts_ms, power_w }),
    );
    let shift = next - b_start;
    samples.extend(
        b.samples
            .iter()
            .filter(|s| s.ts_ms >= b_start)
            .map(|s| Sample {
                ts_ms: s.ts_ms + shift,
                power_w: s.power_w,
            }),
    );
    let mut marks = a.marks.clone();
    marks.extend(b.marks.iter().map(|m| Mark {
        start_ms: m.start_ms + shift,
        end_ms: m.end_ms + shift,
        tolerance_ms: m.tolerance_ms,
    }));
    Case {
        name: format!("{}_{}_{}s", a.name, b.name, standby_ms / 1000),
        samples,
        marks,
    }
}

/// `ms` of the machine's own standby inserted after the last reading at or before `at_ms`.
pub fn insert_pause(c: &Case, at_ms: i64, ms: i64) -> Case {
    let standby = c.standby();
    let cut = c.samples.partition_point(|s| s.ts_ms <= at_ms);
    let at = c.samples[cut - 1].ts_ms;
    let mut samples = c.samples[..cut].to_vec();
    samples.extend(
        (1..)
            .map(|k| at + k * POLL_MS)
            .take_while(|&ts| ts <= at + ms)
            .zip(standby.iter().cycle())
            .map(|(ts_ms, &power_w)| Sample { ts_ms, power_w }),
    );
    samples.extend(c.samples[cut..].iter().map(|s| Sample {
        ts_ms: s.ts_ms + ms,
        power_w: s.power_w,
    }));
    let shift = |t: i64| if t > at { t + ms } else { t };
    Case {
        name: format!("{}_pause_{}s", c.name, ms / 1000),
        samples,
        marks: c
            .marks
            .iter()
            .map(|m| Mark {
                start_ms: shift(m.start_ms),
                end_ms: shift(m.end_ms),
                tolerance_ms: m.tolerance_ms,
            })
            .collect(),
    }
}

/// Removes every reading strictly between `from_ms` and `to_ms`. The marks are left as they
/// are: what a gap does to a boundary is the test's to state.
pub fn cut_gap(c: &Case, from_ms: i64, to_ms: i64) -> Case {
    Case {
        name: format!("{}_gap", c.name),
        samples: c
            .samples
            .iter()
            .filter(|s| s.ts_ms <= from_ms || s.ts_ms >= to_ms)
            .copied()
            .collect(),
        marks: c.marks.clone(),
    }
}

/// The cycle cancelled just before its final spin. The mark ends at the last activity kept.
pub fn truncate_before_final_spin(c: &Case, p: &WasherParams) -> Case {
    let (spin, _, _) = *strokes(&c.samples, p)
        .iter()
        .rfind(|s| s.0.kind == StrokeKind::Spin)
        .expect("a final spin");
    let samples: Vec<Sample> = c
        .samples
        .iter()
        .filter(|s| s.ts_ms < spin.start_ms)
        .copied()
        .collect();
    let end_ms = samples
        .iter()
        .rfind(|s| s.power_w >= p.standby_w)
        .expect("activity before the final spin")
        .ts_ms;
    Case {
        name: format!("{}_cancelled", c.name),
        samples,
        marks: c.marks.iter().map(|m| Mark { end_ms, ..*m }).collect(),
    }
}

/// A minute of standby, `watts` held for `ms`, then a minute of standby, read every second.
pub fn steady_load(standby_w: f64, watts: f64, ms: i64) -> Case {
    const T0: i64 = 1_800_000_000_000;
    const LEAD: i64 = 60_000;
    let samples = (0..=(2 * LEAD + ms) / POLL_MS)
        .map(|k| {
            let t = k * POLL_MS;
            Sample {
                ts_ms: T0 + t,
                power_w: if t >= LEAD && t < LEAD + ms {
                    watts
                } else {
                    standby_w
                },
            }
        })
        .collect();
    Case {
        name: format!("steady_{watts}w_{}min", ms / 60_000),
        samples,
        marks: Vec::new(),
    }
}

/// A dryer run with its steady motor section repeated or cut to make the run last `target_ms`.
/// The first and last 15 s of the run are kept as they are.
pub fn dryer_resize(c: &Case, target_ms: i64) -> Case {
    const EDGE: i64 = 15_000;
    assert!(target_ms > 2 * EDGE, "target must exceed the kept edges");
    let m = *c.marks.first().expect("a run");
    let (s, e) = (c.index_of(m.start_ms), c.index_of(m.end_ms));
    let head_end = c.samples.partition_point(|x| x.ts_ms < m.start_ms + EDGE);
    let tail_start = c.samples.partition_point(|x| x.ts_ms <= m.end_ms - EDGE);
    assert!(s < head_end && head_end < tail_start && tail_start <= e);
    let interval = |i: usize| c.samples[i].ts_ms - c.samples[i - 1].ts_ms;
    let kept: i64 = (s + 1..head_end).chain(tail_start..=e).map(interval).sum();
    let need = target_ms - kept;
    let mut origins: Vec<usize> = (0..head_end).collect();
    let mut have = 0;
    for i in (head_end..tail_start).cycle() {
        if have >= need {
            break;
        }
        have += interval(i);
        origins.push(i);
    }
    origins.extend(tail_start..c.samples.len());
    c.rebuild(format!("{}_{}min", c.name, target_ms / 60_000), &origins)
}
