//! Putting a run in a machine that may run (017 research R1) or hold another order (014 research R6).

use laravel::str::Uuid;

use super::{Into, Marking, checks};
use crate::actions::queue_entries::{self, Details};
use crate::actions::{Refusal, machine_statuses};
use crate::models::{Machine, Order, Others, QueueStep};
use crate::services::LiveFeed;
use crate::services::order_replay::{Run, RunState};
use crate::services::queue_view::QueueView;

impl Marking<'_> {
    /// Checks the machine, and takes out the order in it when that is what was said.
    pub(super) async fn load(&mut self, into: &Into) -> laravel::Result<Details> {
        let shop = self.order.order.shop_id;
        let machine = checks::usable(shop, into, self.waited()).await?;
        if self.asks_about(&machine, into).await? {
            let message = format!("{} is running.", machine.name);
            return Err(Refusal::conflict("machine_running", "machine_id", message));
        }
        match into.others {
            None if !self.waited() => {
                if let Some((other, _)) = self.others_in(machine.id).await?.first() {
                    let message = format!("Order {} is in {}.", other.number, machine.name);
                    return Err(Refusal::conflict("machine_taken", "machine_id", message));
                }
            }
            Some(Others::TakenOut) => self.take_out_others(&machine).await?,
            _ => {}
        }
        Ok(Details {
            run: Some(into.run),
            machine: Some(machine.id),
            running: into.running,
            others: into.others,
            ..Details::default()
        })
    }

    /// `machine` runs and nobody said what that means for the run. Asked inside the save, so a
    /// machine that started since the list was shown counts.
    async fn asks_about(&self, machine: &Machine, into: &Into) -> laravel::Result<bool> {
        if self.waited() || self.packs || into.running.is_some() {
            return Ok(false);
        }
        let live = laravel::resolve::<LiveFeed>().await?.snapshot();
        machine_statuses::is_running(machine, &live, self.by.made.ms).await
    }

    async fn take_out_others(&mut self, machine: &Machine) -> laravel::Result<()> {
        for (other, run) in self.others_in(machine.id).await? {
            let details = Details {
                run: Some(run),
                ..Details::default()
            };
            self.position += 1;
            let (step, at) = (QueueStep::TakeOut, self.position);
            queue_entries::store(&other, step, details, &self.by, at).await?;
        }
        Ok(())
    }

    /// The runs of other orders in `machine`: now, or when the tablet put this one in it. The tablet
    /// could not know that the machine had started again.
    async fn others_in(&self, machine: Uuid) -> laravel::Result<Vec<(Order, Run)>> {
        let view = QueueView::of(self.order.order.shop_id).await?;
        let made_ms = self.by.made.ms;
        let runs: Vec<_> = if self.waited() {
            let last = view.last_in(machine).filter(|(order, run)| {
                let then = order.as_of(made_ms, &[]);
                then.run(*run)
                    .is_some_and(|r| r.state == RunState::In && r.machine == Some(machine))
            });
            last.collect()
        } else {
            view.in_machine(machine).collect()
        };
        let own = self.order.order.id;
        Ok(runs
            .into_iter()
            .filter(|(other, _)| other.order.id != own)
            .map(|(other, run)| (other.order.clone(), run))
            .collect())
    }
}
