//! Which orders a machine holds, and which were in it (014 AS5-5). Nothing here says which cycle
//! was which order's.

use laravel::str::Uuid;
use laravel::time::civil::Date;
use serde::Serialize;

use super::cycles::HistoryDays;
use crate::models::{Order, SaleName, Shop};
use crate::services::order_replay::Run;
use crate::services::order_states::{self, OrderState};
use crate::services::queue_view::QueueView;

#[derive(Debug, Serialize)]
pub struct HeldOrder {
    pub id: Uuid,
    pub number: i64,
    pub name: Option<String>,
}

/// What nobody took out of a machine yet.
#[derive(Debug, Serialize)]
pub struct MachineLoad {
    pub orders: Vec<HeldOrder>,
    /// It started again since, so they may no longer be in it.
    pub again: bool,
}

impl MachineLoad {
    /// None for an empty machine.
    pub async fn of(view: &QueueView, machine: Uuid) -> laravel::Result<Option<Self>> {
        let mut held = orders_of(view.in_machine(machine));
        let again = held.is_empty();
        if again {
            held = orders_of(view.last_in(machine));
        }
        if held.is_empty() {
            return Ok(None);
        }
        let mut names = SaleName::of(held.iter().map(|o| o.sale_id)).await?;
        let orders = held.into_iter().map(|order| HeldOrder {
            id: order.id,
            number: order.number,
            name: names.remove(&order.sale_id),
        });
        Ok(Some(Self {
            orders: orders.collect(),
            again,
        }))
    }
}

fn orders_of<'a>(runs: impl Iterator<Item = (&'a OrderState, Run)>) -> Vec<&'a Order> {
    let mut orders: Vec<_> = runs.map(|(state, _)| &state.order).collect();
    orders.dedup_by_key(|order| order.id);
    orders
}

/// An order's time in a machine.
#[derive(Debug, PartialEq, Serialize)]
pub struct MachineStay {
    pub id: Uuid,
    pub number: i64,
    pub name: Option<String>,
    pub from_ms: i64,
    /// None while it is in it.
    pub to_ms: Option<i64>,
}

impl MachineStay {
    /// Those put in on the days `CycleHistory` shows for `before`, the last one first.
    pub async fn list(
        shop: &Shop,
        machine: Uuid,
        before: Option<Date>,
        now_ms: i64,
    ) -> laravel::Result<Vec<Self>> {
        let days = HistoryDays::before(before, shop, now_ms)?;
        let orders = order_states::put_in(shop.id, machine, days.from_ms, days.to_ms).await?;
        let names = SaleName::of(orders.iter().map(|o| o.sale.id)).await?;
        let mut stays = Vec::new();
        for order in &orders {
            for run in order.now.runs.iter().filter(|r| r.machine == Some(machine)) {
                let put_in = run.put_in.map(|p| p.ms);
                let Some(from_ms) = put_in.filter(|ms| days.contains(*ms)) else {
                    continue;
                };
                stays.push(Self {
                    id: order.order.id,
                    number: order.order.number,
                    name: names.get(&order.sale.id).cloned(),
                    from_ms,
                    to_ms: order.out_ms(run.run),
                });
            }
        }
        stays.sort_by_key(|s| std::cmp::Reverse((s.from_ms, s.id)));
        stays.dedup();
        Ok(stays)
    }
}
