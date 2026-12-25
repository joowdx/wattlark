//! The queue of a shop beside its machines: what each machine holds, and which of them started
//! again after their load (014 research R5, 017 research R4).

mod watching;

use std::collections::HashMap;

use laravel::str::Uuid;

use crate::models::{ApplianceProfile, Cycle, Order};
use crate::services::order_replay::{Run, RunState};
use crate::services::order_states::{self, OrderState};
use watching::Work;

pub struct QueueView {
    /// Those sold first at the front.
    pub orders: Vec<OrderState>,
    work: HashMap<(Uuid, Run), Work>,
}

impl QueueView {
    /// `orders` that no machine holds.
    pub fn beside(orders: Vec<OrderState>) -> Self {
        let work = HashMap::new();
        Self { orders, work }
    }

    /// Read with a fixed number of queries, but for clothes that joined others whose cycles matter
    /// from longer before.
    pub async fn of(shop: Uuid) -> laravel::Result<Self> {
        let orders = order_states::in_queue(shop).await?;
        let quiet = ApplianceProfile::quiet_ms_in(shop).await?;
        let longest = quiet.values().copied().max().unwrap_or_default();
        let mut left = Vec::new();
        let mut read_ms = None;
        let from_ms = loop {
            let watched = watching::watched(orders.iter().chain(&left), &quiet);
            let Some(from_ms) = watching::oldest(&watched) else {
                return Ok(Self::beside(orders));
            };
            if read_ms.is_some_and(|read_ms| read_ms <= from_ms) {
                break from_ms;
            }
            read_ms = Some(from_ms);
            // Clothes can have joined others that went in up to so long before, and what was said
            // up to so long before that still counts.
            left = order_states::that_said(shop, from_ms - 2 * longest, longest, &orders).await?;
        };
        let cycles = Cycle::not_ended_by(shop, from_ms).await?;
        let known = || orders.iter().chain(&left);
        let work = watching::work(known(), &quiet, &cycles);
        Ok(Self { work, orders })
    }

    pub fn started_again(&self, order: Uuid, run: Run) -> bool {
        self.work.get(&(order, run)).is_some_and(|w| w.again)
    }

    pub fn finished_ms(&self, order: Uuid, run: Run) -> Option<i64> {
        self.work.get(&(order, run))?.finished_ms
    }

    pub fn old_run_until_ms(&self, order: Uuid, run: Run) -> Option<i64> {
        self.work.get(&(order, run))?.old_run_until_ms
    }

    /// The runs in `machine` now, with their orders. After it started again it holds none of them.
    pub fn in_machine(&self, machine: Uuid) -> impl Iterator<Item = (&OrderState, Run)> {
        self.last_in(machine)
            .filter(|(order, run)| !self.started_again(order.order.id, *run))
    }

    /// The orders in `machine` now, but `order`.
    pub fn others_in(&self, machine: Uuid, order: Uuid) -> Vec<&Order> {
        let held = self.in_machine(machine).map(|(other, _)| &other.order);
        let mut others: Vec<_> = held.filter(|other| other.id != order).collect();
        others.dedup_by_key(|other| other.id);
        others
    }

    /// The runs nobody took out of `machine` yet, whether or not it started again.
    pub fn last_in(&self, machine: Uuid) -> impl Iterator<Item = (&OrderState, Run)> {
        self.orders
            .iter()
            .flat_map(|order| order.now.runs.iter().map(move |run| (order, run)))
            .filter(move |(_, now)| now.state == RunState::In && now.machine == Some(machine))
            .map(|(order, now)| (order, now.run))
    }
}
