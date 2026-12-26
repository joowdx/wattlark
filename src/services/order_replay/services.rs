use laravel::str::Uuid;

use super::applying::Replay;
use super::{Addition, Entry, NoEffect, PartNow, Stage, Step};

impl PartNow {
    pub(super) fn new(stage: Stage, since_ms: i64) -> Self {
        Self {
            stage,
            since_ms,
            undoes_next: None,
        }
    }

    /// `entry` did something to this part, which is at `stage` now.
    fn moved(&mut self, entry: &Entry, stage: Stage) {
        self.undoes_next = Some(entry.id);
        if self.stage != stage {
            self.stage = stage;
            self.since_ms = entry.ts_ms;
        }
    }
}

/// The two parts of an order: its laundry, and its tracked services, which go together (021
/// research R13).
impl Replay {
    /// Applies the steps, and between them what was `added`, in the order of their times.
    pub(super) fn take_all(&mut self, standing: &[&Entry], added: &[Addition]) {
        let mut times: Vec<i64> = added.iter().filter(|a| a.tracked).map(|a| a.ms).collect();
        times.sort_unstable();
        let mut times = times.into_iter().peekable();
        for entry in standing {
            while let Some(ms) = times.next_if(|ms| *ms < entry.ts_ms) {
                self.add(ms);
            }
            self.take(entry);
        }
        times.for_each(|ms| self.add(ms));
    }

    /// There is more to do for the services: those that were ready are in progress again.
    fn add(&mut self, ms: i64) {
        let before = self.stage();
        match &mut self.services {
            _ if before == Stage::Released => {}
            Some(services) if services.stage == Stage::Ready => {
                services.stage = Stage::InProgress;
                services.since_ms = ms;
            }
            Some(_) => {}
            None => self.services = Some(PartNow::new(Stage::ToDo, ms)),
        }
        if self.stage() != before {
            self.since_ms = ms;
        }
    }

    /// Whether the services may be started, or finished, now.
    pub(super) fn serve(&mut self, step: &Step) -> Result<(), NoEffect> {
        let services = self.services.as_ref().ok_or(NoEffect::NoService)?;
        match (services.stage, *step == Step::Started) {
            (Stage::ToDo, true) => self.handled = true,
            (Stage::ToDo, false) => return Err(NoEffect::NotStarted),
            (_, true) => return Err(NoEffect::AlreadyStarted),
            (Stage::InProgress, false) => {}
            (_, false) => return Err(NoEffect::AlreadyFinished),
        }
        Ok(())
    }

    /// Moves the parts that `entry` did something to: a release is over both.
    pub(super) fn follow(&mut self, entry: &Entry) {
        let laundry = self.laundry_stage();
        let (laundry, services) = match entry.step {
            Step::Named | Step::Undo { .. } => (None, None),
            Step::Released { .. } => (Some(Stage::Released), Some(Stage::Released)),
            Step::Started => (None, Some(Stage::InProgress)),
            Step::Finished => (None, Some(Stage::Ready)),
            _ => (Some(laundry), None),
        };
        let parts = [(&mut self.laundry, laundry), (&mut self.services, services)];
        for (part, stage) in parts {
            if let Some((part, stage)) = part.as_mut().zip(stage) {
                part.moved(entry, stage);
            }
        }
    }

    /// The last step of each part: any of them can be taken back.
    pub(super) fn undoes_next(&self) -> [Option<Uuid>; 2] {
        [&self.laundry, &self.services].map(|part| part.as_ref().and_then(|p| p.undoes_next))
    }

    /// An order is ready when each of its parts is.
    pub(super) fn stage(&self) -> Stage {
        let parts = self.laundry.iter().chain(&self.services);
        parts.map(|part| part.stage).min().unwrap_or(Stage::Ready)
    }
}
