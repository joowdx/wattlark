//! The window a readings page shows (008 R1, R2, R4): from the checked query or the default, the
//! padded span the chart loads, and the step links.

use laravel::str::Uuid;
use serde::Serialize;

use crate::actions::reading_series::Span;
use crate::models::Reading;
use crate::support::shop_time;

/// data-model.md WindowLimits.
pub const MIN_MS: i64 = 60_000;
pub const MAX_MS: i64 = 43_200_000;
/// The default window's length.
pub const DEFAULT_MS: i64 = 3_600_000;
/// A `to` this far past the server's now is read as now, so a browser clock a little ahead is
/// not refused (R2).
pub const LATE_MS: i64 = 60_000;

/// What the query asked for, already checked by the handler's rules.
#[derive(Clone, Copy, Debug)]
pub enum Asked {
    Default,
    /// The last this many seconds, following now.
    Last(i64),
    Between(i64, i64),
}

/// data-model.md ReadingWindow.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct ReadingWindow {
    pub from_ms: i64,
    pub to_ms: i64,
    pub live: bool,
    pub now_ms: i64,
}

/// data-model.md WindowLimits.
#[derive(Debug, Serialize)]
pub struct WindowLimits {
    pub min_ms: i64,
    pub max_ms: i64,
}

impl WindowLimits {
    pub const SERVER: Self = Self {
        min_ms: MIN_MS,
        max_ms: MAX_MS,
    };
}

impl ReadingWindow {
    pub async fn load(
        asked: Asked,
        shop_id: Uuid,
        machine_id: Uuid,
        now_ms: i64,
    ) -> laravel::Result<Self> {
        Ok(match asked {
            Asked::Last(seconds) => Self::live(seconds * 1000, now_ms),
            Asked::Between(from, to) if to >= now_ms => Self::live(to - from, now_ms),
            Asked::Between(from_ms, to_ms) => Self {
                from_ms,
                to_ms,
                live: false,
                now_ms,
            },
            Asked::Default => match Reading::latest_of_machine(shop_id, machine_id).await? {
                Some(r) if r.ts_ms < now_ms - DEFAULT_MS => Self {
                    from_ms: r.ts_ms + 1 - DEFAULT_MS,
                    to_ms: r.ts_ms + 1,
                    live: false,
                    now_ms,
                },
                _ => Self::live(DEFAULT_MS, now_ms),
            },
        })
    }

    fn live(len: i64, now_ms: i64) -> Self {
        Self {
            from_ms: now_ms - len.clamp(MIN_MS, MAX_MS),
            to_ms: now_ms,
            live: true,
            now_ms,
        }
    }

    pub fn length_ms(&self) -> i64 {
        self.to_ms - self.from_ms
    }

    pub fn span(&self) -> Span {
        Span {
            from_ms: self.from_ms,
            to_ms: self.to_ms,
        }
    }

    /// Half a window each side, never past now, so a gesture redraws from loaded points (R4).
    pub fn padded(&self) -> Span {
        let half = self.length_ms() / 2;
        Span {
            from_ms: self.from_ms - half,
            to_ms: (self.to_ms + half).min(self.now_ms.max(self.to_ms)),
        }
    }
}

/// data-model.md WindowLinks: page addresses, none where the step would pass now.
#[derive(Debug, Serialize)]
pub struct WindowLinks {
    pub back: String,
    pub forward: Option<String>,
    pub day_back: String,
    pub day_forward: Option<String>,
    pub now: String,
}

impl WindowLinks {
    pub fn new(path: &str, w: &ReadingWindow, zone: &str) -> laravel::Result<Self> {
        let len = w.length_ms();
        let link = |from: i64, to: i64| address(path, from, to, w.now_ms, zone);
        let day = |ms: i64, days: i64| shop_time::add_days(ms, days, zone);
        let (forward, day_forward) = if w.live {
            (None, None)
        } else {
            (
                Some(link(w.from_ms + len, w.to_ms + len)?),
                Some(link(day(w.from_ms, 1)?, day(w.to_ms, 1)?)?),
            )
        };
        Ok(Self {
            back: link(w.from_ms - len, w.to_ms - len)?,
            forward,
            day_back: link(day(w.from_ms, -1)?, day(w.to_ms, -1)?)?,
            day_forward,
            now: path.to_owned(),
        })
    }
}

/// `?from&to` for a past window; `?last=` for one reaching now, which then follows it (AS5-1).
fn address(path: &str, from: i64, to: i64, now: i64, zone: &str) -> laravel::Result<String> {
    let len = (to - from).clamp(MIN_MS, MAX_MS);
    if to >= now {
        return Ok(format!("{path}?last={}", (len + 500) / 1000));
    }
    let from = to - len;
    Ok(format!(
        "{path}?from={}&to={}",
        shop_time::local_text(from, zone)?,
        shop_time::local_text(to, zone)?
    ))
}
