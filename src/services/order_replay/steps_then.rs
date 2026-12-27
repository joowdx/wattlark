//! The steps of a queue as they are now, and as they were at the time of a mark (028 research R3).

use laravel::str::Uuid;

use super::Stage;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum At {
    Step(Uuid),
    Ready,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnStep {
    pub id: Uuid,
    pub name: String,
    /// 0 is the first.
    pub place: i64,
    pub removed_ms: Option<i64>,
    /// The step before it when it was removed.
    pub before: Option<Uuid>,
}

/// A queue of the shop, also a removed one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueueSteps {
    pub id: Uuid,
    /// The one the shop started with; its In progress has its id.
    pub original: bool,
    pub steps: Vec<OwnStep>,
}

impl QueueSteps {
    pub fn first(&self) -> Uuid {
        let first = self.steps.iter().find(|s| s.place == 0);
        first.map_or(self.id, |s| s.id)
    }

    /// `at` with the steps in use at `ms`: a removed one stands for the one before it.
    pub fn then(&self, at: At, ms: i64) -> At {
        let At::Step(mut id) = at else { return at };
        // Each step goes back at most once, whatever the rows say.
        for _ in &self.steps {
            let gone = |s: &&OwnStep| s.id == id && s.removed_ms.is_some_and(|gone| gone <= ms);
            let Some(step) = self.steps.iter().find(gone) else {
                break;
            };
            id = step.before.unwrap_or_else(|| self.first());
        }
        At::Step(id)
    }

    pub fn now(&self, at: At) -> At {
        self.then(at, i64::MAX)
    }

    pub fn name(&self, at: At) -> String {
        match at {
            At::Ready => "Ready".to_owned(),
            At::Step(id) => {
                let step = self.steps.iter().find(|s| s.id == id);
                step.map(|s| s.name.clone()).unwrap_or_default()
            }
        }
    }

    /// Its place among the steps, Ready last.
    pub fn place(&self, at: At) -> i64 {
        match at {
            At::Ready => i64::MAX,
            At::Step(id) => {
                let step = self.steps.iter().find(|s| s.id == id);
                step.map_or(0, |s| s.place)
            }
        }
    }

    pub(super) fn stage(&self, at: Option<At>) -> Stage {
        match at {
            None => Stage::Released,
            Some(At::Ready) => Stage::Ready,
            Some(At::Step(id)) if id == self.first() => Stage::ToDo,
            Some(At::Step(_)) => Stage::InProgress,
        }
    }
}
