//! The 014 floor whose machines have meters, so that they really run, and the answers about them.
#![allow(dead_code)]

pub mod busy;
pub mod calls;
pub mod older;
pub mod on_file;
pub mod rebuild;
pub use crate::f014_common as f014;
pub mod meters;

pub use f014::*;
pub use meters::{Metered, metered};

use app::models::Machine;
use serde_json::{Value, json};

/// `step` with what was said about the machine that runs: `in_it` or `stopped`.
pub fn said(mut step: Value, running: &str) -> Value {
    step["running"] = json!(running);
    step
}

pub fn moved(run: Value, machine: &Machine) -> Value {
    json!({ "step": "move", "run": run, "machine_id": machine.id })
}

impl Floor<'_> {
    /// `machine` with a meter that records: free.
    pub async fn free(&self, machine: &Machine) -> Metered {
        metered(self.app, &self.p.shop, machine, self.now()).await
    }

    /// `machine` with a meter, in a cycle that started 20 minutes ago; and when that was.
    pub async fn running(&self, machine: &Machine) -> (Metered, i64) {
        let on = self.free(machine).await;
        let started = on.starts(self.now() - 20 * MIN).await;
        (on, started)
    }
}
