//! Daily retention (001 FR-020): raw readings older than [`RAW_KEPT_MS`] are replaced by minute
//! summaries, which are kept forever.

use laravel::str::Uuid;
use std::collections::BTreeMap;

use crate::models::{RAW_KEPT_MS, Reading, ReadingMinute};
use crate::services::recorder::minutes::MinuteSummary;
use crate::support::transaction;

pub const RETENTION_EVERY_MS: i64 = 86_400_000;
/// Readings handled per transaction, so the pollers' writes are never held up for long.
const CHUNK_MS: i64 = 3_600_000;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Report {
    /// Minute summaries written.
    pub minutes: u64,
    /// Raw readings deleted.
    pub deleted: u64,
}

/// Summarises and deletes every raw reading in a minute that ended more than [`RAW_KEPT_MS`]
/// before `now_ms`.
pub async fn run(now_ms: i64) -> laravel::Result<Report> {
    let cutoff = MinuteSummary::minute_of(now_ms - RAW_KEPT_MS);
    let mut report = Report::default();
    for channel in Reading::channels_before(cutoff).await? {
        while let Some(first) = Reading::first_before(channel, cutoff).await? {
            let from = MinuteSummary::minute_of(first.ts_ms);
            let to = (from + CHUNK_MS).min(cutoff);
            let r = chunk(channel, from, to).await?;
            report.minutes += r.minutes;
            report.deleted += r.deleted;
        }
    }
    Ok(report)
}

/// One channel's readings in `[from, to)`, both minute boundaries.
async fn chunk(channel: Uuid, from: i64, to: i64) -> laravel::Result<Report> {
    let rows = Reading::between(channel, from, to).await?;
    let prev = Reading::last_before(channel, from).await?;
    let next = Reading::first_from(channel, to).await?;
    let mut by_minute: BTreeMap<i64, Vec<Reading>> = BTreeMap::new();
    for r in rows {
        by_minute
            .entry(MinuteSummary::minute_of(r.ts_ms))
            .or_default()
            .push(r);
    }
    let groups: Vec<(i64, Vec<Reading>)> = by_minute.into_iter().collect();
    let summaries: Vec<ReadingMinute> = groups
        .iter()
        .enumerate()
        .filter_map(|(i, (minute, group))| {
            let before = match i {
                0 => prev.as_ref(),
                _ => groups[i - 1].1.last(),
            };
            let after = match groups.get(i + 1) {
                Some((_, g)) => g.first(),
                None => next.as_ref(),
            };
            let s = MinuteSummary::summarise(*minute, before, group, after)?;
            Some(stored(channel, &group[0], s))
        })
        .collect();
    transaction::write(async || {
        let mut report = Report::default();
        for s in &summaries {
            report.minutes += u64::from(s.store().await?);
        }
        report.deleted = Reading::prune(channel, from, to).await?;
        Ok(report)
    })
    .await
}

fn stored(channel_id: Uuid, head: &Reading, s: MinuteSummary) -> ReadingMinute {
    ReadingMinute {
        channel_id,
        minute_ms: s.minute_ms,
        shop_id: head.shop_id,
        machine_id: head.machine_id,
        samples: s.samples,
        power_avg_w: s.power_avg_w,
        power_min_w: s.power_min_w,
        power_max_w: s.power_max_w,
        voltage_avg_v: s.voltage_avg_v,
        current_avg_a: s.current_avg_a,
        energy_wh: s.energy_wh,
        relay_off_any: s.relay_off_any,
    }
}
