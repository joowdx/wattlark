use laravel::model::model;
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::models::MachineKind;
use crate::services::order_replay::{Entry, Run, Step};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum QueueStep {
    PutIn,
    Move,
    TakeOut,
    StillIn,
    NotDone,
    Packed,
    /// The tracked services of the order, together (021).
    Started,
    Finished,
    Released,
    Named,
    Undo,
}

/// What was said about a machine that ran when a run was put in it (017 R2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Running {
    /// The clothes were in it when it started.
    InIt,
    /// It had stopped; only its meter still said that it runs.
    Stopped,
}

/// What was said about the order that was in the machine already (014 R6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Others {
    TakenOut,
    Together,
}

/// One step somebody marked on an order. Never changed or deleted; a mistake is undone by another.
#[model]
pub struct QueueEntry {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub order_id: Uuid,
    pub step: QueueStep,
    pub run_kind: Option<MachineKind>,
    /// Which of the washes or dries sold, from 1.
    pub run_no: Option<i64>,
    pub machine_id: Option<Uuid>,
    /// Only for a run put in or moved to a machine; None when nobody was asked.
    pub running: Option<Running>,
    pub others: Option<Others>,
    pub reason: Option<String>,
    pub undoes_id: Option<Uuid>,
    pub user_id: Uuid,
    /// When it was made.
    pub ts_ms: i64,
    /// When the server got it.
    pub arrived_ms: i64,
    pub time_certain: bool,
    pub phone_id: Option<Uuid>,
    pub submit_key: String,
    /// Its place in its submission, from 1.
    pub position: i64,
    /// The queue of a step in it, and the steps it goes from and to; a finished one goes to Ready. Read
    /// with [`Movement::of`](super::Movement::of), as older rows have none of them (028).
    pub queue_id: Option<Uuid>,
    pub from_step_id: Option<Uuid>,
    pub to_step_id: Option<Uuid>,
    /// What the step it goes to was called then.
    pub step_name: Option<String>,
    /// Whether something of the order stayed in the shop after this release.
    #[default]
    pub leaves_some: bool,
}

impl QueueEntry {
    /// Whether the submission `key` was saved already.
    pub async fn known(shop: Uuid, key: &str) -> laravel::Result<bool> {
        Self::query()
            .filter(Self::shop_id.eq(shop))
            .filter(Self::submit_key.eq(key.to_owned()))
            .exists()
            .await
    }

    /// The wash or dry it is about.
    pub fn run(&self) -> Option<Run> {
        Some(Run {
            kind: self.run_kind?,
            no: self.run_no?,
        })
    }

    /// As the replay reads it; None for a row that lacks what its step needs, which the database
    /// refuses.
    pub fn to_replay(&self) -> Option<Entry> {
        let step = match self.step {
            QueueStep::PutIn => Step::PutIn {
                run: self.run()?,
                machine: self.machine_id?,
                running: self.running,
                others: self.others,
            },
            QueueStep::Move => Step::Move {
                run: self.run()?,
                machine: self.machine_id?,
                running: self.running,
                others: self.others,
            },
            QueueStep::TakeOut => Step::TakeOut { run: self.run()? },
            QueueStep::StillIn => Step::StillIn { run: self.run()? },
            QueueStep::NotDone => Step::NotDone {
                run: self.run()?,
                reason: self.reason.clone()?,
            },
            QueueStep::Packed => Step::Packed,
            QueueStep::Started => Step::Started,
            QueueStep::Finished => Step::Finished,
            QueueStep::Released => Step::Released {
                reason: self.reason.clone(),
            },
            QueueStep::Named => Step::Named,
            QueueStep::Undo => Step::Undo {
                undoes: self.undoes_id?,
            },
        };
        Some(Entry {
            id: self.id,
            submission: self.submit_key.clone(),
            position: self.position,
            step,
            ts_ms: self.ts_ms,
            arrived_ms: self.arrived_ms,
        })
    }
}
