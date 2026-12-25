//! Stores what each machine's detector decides (contracts/detector.md, Journal). Every write is
//! idempotent, so replaying stored readings never duplicates or loses a record (FR-011).

use laravel::str::Uuid;

use super::{Detector, OpenCycle, Output, Sample};
use crate::models::{
    ApplianceProfile, Cycle, CycleClosing, CycleGap, Event, Machine, ProfileParams, Reading, Shop,
    UnrecognisedActivity, Witness,
};
use crate::support::transaction;

/// How far back a restart replays stored readings.
pub const RESUME_MAX_MS: i64 = 86_400_000;

/// A machine's detector and who meters it.
#[derive(Debug)]
pub struct Feed {
    pub witness: Witness,
    detector: Detector,
    /// The witness of a profile change still waiting for the activity to end.
    next: Option<Witness>,
}

impl Feed {
    /// Feeds one stored reading and stores what it decided. Returns the cycles that changed,
    /// by start.
    pub async fn feed(&mut self, s: Sample) -> laravel::Result<Vec<i64>> {
        let out = self.detector.feed(s);
        self.store(out).await
    }

    /// The meter stopped metering this machine: its open cycle can no longer finish.
    pub async fn meter_changed(&mut self) -> laravel::Result<Vec<i64>> {
        let out = self.detector.meter_changed();
        self.store(out).await
    }

    /// No reading has come by `ts_ms` (see [`Detector::quiet_until`]).
    pub async fn quiet_until(&mut self, ts_ms: i64) -> laravel::Result<Vec<i64>> {
        let out = self.detector.quiet_until(ts_ms);
        self.store(out).await
    }

    async fn store(&mut self, out: Vec<Output>) -> laravel::Result<Vec<i64>> {
        apply(self.witness, &out).await?;
        self.settle();
        Ok(touched(&out))
    }

    /// The profile the next activity is detected with (US5-AS3).
    pub fn profile_id(&self) -> Uuid {
        self.next.unwrap_or(self.witness).profile_id
    }

    /// Moves to `profile`; an open cycle keeps its own (US5-AS3). Without one, the new profile
    /// rereads what is going on from its start: a dryer set up as a washer counts its run.
    pub async fn change_profile(
        &mut self,
        profile: &ApplianceProfile,
        now_ms: i64,
    ) -> laravel::Result<Vec<i64>> {
        if self.detector.open_cycle().is_some() {
            self.set_profile(profile)?;
            return Ok(Vec::new());
        }
        let (machine, device) = (self.witness.machine_id, self.witness.channel_id);
        let s = setup(machine, device, Some(profile.id)).await?;
        let from_ms = Cycle::latest_end(machine)
            .await?
            .map_or(i64::MIN, |e| e + 1)
            .max(now_ms - RESUME_MAX_MS);
        let (prev, readings) = readings_since(s.witness, from_ms).await?;
        let mut detector = Detector::new(&s.params, s.gap_ms);
        detector.last = prev;
        let out = readings
            .into_iter()
            .flat_map(|r| detector.feed(r))
            .collect();
        *self = Self {
            witness: s.witness,
            detector,
            next: None,
        };
        self.store(out).await
    }

    /// Detects with `profile` from the next activity on; an open cycle keeps its own.
    pub fn set_profile(&mut self, profile: &ApplianceProfile) -> laravel::Result<()> {
        self.detector.set_profile(&profile.parsed()?);
        self.next = Some(Witness {
            profile_id: profile.id,
            profile_validated: profile.validated,
            ..self.witness
        });
        self.settle();
        Ok(())
    }

    fn settle(&mut self) {
        if !self.detector.profile_pending()
            && let Some(w) = self.next.take()
        {
            self.witness = w;
        }
    }
}

fn touched(outputs: &[Output]) -> Vec<i64> {
    let mut starts: Vec<i64> = outputs.iter().filter_map(Output::cycle).collect();
    starts.dedup();
    starts
}

/// Applies a feed's outputs in order, in one transaction.
pub async fn apply(w: Witness, outputs: &[Output]) -> laravel::Result<()> {
    if outputs.is_empty() {
        return Ok(());
    }
    transaction::write(async || {
        for o in outputs {
            apply_one(w, *o).await?;
        }
        Ok(())
    })
    .await
}

async fn apply_one(w: Witness, o: Output) -> laravel::Result<()> {
    let machine = w.machine_id;
    match o {
        Output::Opened { started_ms } => Cycle::open(w, started_ms).await,
        Output::Flagged { started_ms, flag } => Cycle::flag(machine, started_ms, flag).await,
        Output::GapSeen {
            from_ms,
            to_ms,
            cycle: Some(started_ms),
        } => {
            let Some(c) = Cycle::find_started(machine, started_ms).await? else {
                return Ok(());
            };
            for event in Event::losses_overlapping(w.channel_id, from_ms, to_ms).await? {
                CycleGap::link(c.id, event).await?;
            }
            Ok(())
        }
        Output::GapSeen { cycle: None, .. } => Ok(()),
        Output::Closed {
            started_ms,
            ended_ms,
            reason,
            energy_wh,
            peak_w,
        } => {
            let closing = CycleClosing {
                ended_ms,
                reason,
                energy_wh,
                peak_w,
            };
            Cycle::close(machine, started_ms, closing).await
        }
        Output::Unrecognised {
            started_ms,
            ended_ms,
            energy_wh,
            peak_w,
        } => UnrecognisedActivity::record(w, started_ms, ended_ms, energy_wh, peak_w).await,
    }
}

/// What a detector for `machine` metered through `device` needs.
struct Setup {
    witness: Witness,
    params: ProfileParams,
    gap_ms: i64,
}

async fn setup(machine: Uuid, device: Uuid, profile: Option<Uuid>) -> laravel::Result<Setup> {
    let m = Machine::find(machine)
        .await?
        .ok_or_else(|| laravel::Error::msg("no such machine"))?;
    let profile = ApplianceProfile::find_by_id(profile.unwrap_or(m.profile_id))
        .await?
        .ok_or_else(|| laravel::Error::msg("the machine's profile is not stored"))?;
    let gap_ms = Shop::find(m.shop_id)
        .await?
        .map_or(0, |s| s.gap_threshold_s * 1000);
    Ok(Setup {
        witness: Witness {
            shop_id: m.shop_id,
            machine_id: m.id,
            channel_id: device,
            profile_id: profile.id,
            profile_validated: profile.validated,
        },
        params: profile.parsed()?,
        gap_ms,
    })
}

/// Runs a fresh detector over the machine's stored readings in `[from_ms, to_ms)` and stores
/// what it decides. A change of meter in the readings ends the open cycle there.
pub async fn replay_machine(machine: &Machine, from_ms: i64, to_ms: i64) -> laravel::Result<()> {
    let readings = Reading::of_machine_between(machine.shop_id, machine.id, from_ms, to_ms).await?;
    let mut feed: Option<Feed> = None;
    for r in readings {
        if let Some(f) = feed.as_mut()
            && f.witness.channel_id != r.channel_id
        {
            f.meter_changed().await?;
            feed = None;
        }
        let f = match feed.as_mut() {
            Some(f) => f,
            None => {
                let s = setup(machine.id, r.channel_id, None).await?;
                let detector = Detector::new(&s.params, s.gap_ms);
                feed.insert(Feed {
                    witness: s.witness,
                    detector,
                    next: None,
                })
            }
        };
        f.feed(sample(&r)).await?;
    }
    Ok(())
}

/// Rebuilds the machine's detector after a restart (research R6), replaying its readings from the
/// open cycle's start or the last record's end, at most [`RESUME_MAX_MS`] back, and stores what
/// the replay finds. An open cycle keeps the profile it started on. Returns the cycles touched.
pub async fn resume(machine: Uuid, device: Uuid, now_ms: i64) -> laravel::Result<(Feed, Vec<i64>)> {
    let open_row = Cycle::open_of_machine(machine).await?;
    let s = setup(machine, device, open_row.as_ref().map(|c| c.profile_id)).await?;
    let open = open_row.map(|c| OpenCycle {
        started_ms: c.started_ms,
        spans_gap: c.spans_gap,
        boundary_uncertain: c.boundary_uncertain,
    });
    let from_ms = match open {
        Some(o) => o.started_ms,
        None => Cycle::latest_end(machine)
            .await?
            .map_or(i64::MIN, |e| e + 1),
    }
    .max(now_ms - RESUME_MAX_MS);
    let (prev, readings) = readings_since(s.witness, from_ms).await?;
    let (detector, out) = Detector::resume(&s.params, s.gap_ms, open, prev, readings);
    let mut feed = Feed {
        witness: s.witness,
        detector,
        next: None,
    };
    let current = Machine::find(machine).await?.map(|m| m.profile_id);
    if let Some(id) = current.filter(|id| *id != feed.witness.profile_id)
        && let Some(p) = ApplianceProfile::find_by_id(id).await?
    {
        feed.set_profile(&p)?;
    }
    let touched = feed.store(out).await?;
    Ok((feed, touched))
}

/// The witness's device's readings of its machine from `from_ms` on, and the one before them.
async fn readings_since(
    w: Witness,
    from_ms: i64,
) -> laravel::Result<(Option<Sample>, Vec<Sample>)> {
    let readings = Reading::of_machine_between(w.shop_id, w.machine_id, from_ms, i64::MAX)
        .await?
        .iter()
        .filter(|r| r.channel_id == w.channel_id)
        .map(sample)
        .collect();
    let prev = Reading::last_before(w.channel_id, from_ms)
        .await?
        .map(|r| sample(&r));
    Ok((prev, readings))
}

/// The meter metering `machine` was disabled: its open activity ends in the gap at once
/// (US3-AS8). Returns the cycles that changed, by start.
pub async fn metering_stopped(
    machine: Uuid,
    device: Uuid,
    now_ms: i64,
) -> laravel::Result<Vec<i64>> {
    let (mut feed, _) = resume(machine, device, now_ms).await?;
    let out = feed.detector.stopped();
    feed.store(out).await
}

fn sample(r: &Reading) -> Sample {
    Sample {
        ts_ms: r.ts_ms,
        power_w: r.power_w,
    }
}
