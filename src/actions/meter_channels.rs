//! Which machine each channel of one meter measures, saved together (022 US4).

use laravel::str::Uuid;
use std::collections::HashSet;

use super::Refusal;
use super::machine_channels::{assign, machine_of, machine_taken, reload, unassign};
use crate::models::{Fitting, Machine, Meter, MeterChannel};
use crate::services::Drivers;
use crate::services::recorder::Recorder;
use crate::support::transaction;

/// One channel and the machine it is to measure; none takes its machine off.
#[derive(Debug, Clone, Copy)]
pub struct Wanted {
    pub channel_id: Uuid,
    pub machine_id: Option<Uuid>,
}

/// A wanted machine that is not on its channel yet, with its place in the request.
struct Change {
    field: String,
    channel: Uuid,
    machine: Option<Machine>,
}

pub struct Fitters<'a> {
    pub drivers: &'a Drivers,
    pub recorder: &'a Recorder,
}

/// Fits the machines as wanted, all or none. Channels left out stay as they are. A machine that
/// another channel or meter measures is refused unless `move_it`; machines may change places.
pub async fn change(
    actor: Uuid,
    meter: &Meter,
    wanted: &[Wanted],
    move_it: bool,
    with: Fitters<'_>,
    now_ms: i64,
) -> laravel::Result<()> {
    let touched = transaction::write(async || {
        let changes = changes(meter, wanted).await?;
        let vacated: HashSet<Uuid> = changes.iter().map(|c| c.channel).collect();
        if !move_it {
            check_free(&changes, &vacated, with.drivers).await?;
        }
        let mut touched = Vec::new();
        for channel in &vacated {
            if let Some(open) = Fitting::open_for_channel(*channel).await?
                && let Some(holder) = Machine::find(open.machine_id).await?
            {
                touched.extend(unassign(actor, &holder, now_ms).await?);
            }
        }
        for change in &changes {
            if let Some(machine) = &change.machine {
                touched.extend(assign(actor, machine, change.channel, now_ms).await?);
            }
        }
        Ok(touched)
    })
    .await?;
    reload(&touched, with.recorder).await
}

/// The channels whose machine changes, each checked to be of this meter and its machine to be of
/// this shop and wanted once.
async fn changes(meter: &Meter, wanted: &[Wanted]) -> laravel::Result<Vec<Change>> {
    let channels = MeterChannel::of(meter.id).await?;
    let fitted = Fitting::open_for_meter(meter.id).await?;
    let (mut seen_channels, mut seen_machines) = (HashSet::new(), HashSet::new());
    let mut changes = Vec::new();
    for (index, one) in wanted.iter().enumerate() {
        let field = format!("channels.{index}.machine_id");
        let known = channels.iter().any(|c| c.id == one.channel_id);
        if !known || !seen_channels.insert(one.channel_id) {
            let message = "This is not a channel of this meter.";
            return Err(Refusal::lacking("invalid", field, message));
        }
        let machine = match one.machine_id {
            Some(id) => Some(machine_of(meter.shop_id, id, field.clone()).await?),
            None => None,
        };
        if one.machine_id.is_some_and(|id| !seen_machines.insert(id)) {
            let message = "Choose each machine once.";
            return Err(Refusal::lacking("invalid", field, message));
        }
        let now_on = fitted.iter().find(|f| f.channel_id == one.channel_id);
        if now_on.map(|f| f.machine_id) != one.machine_id {
            changes.push(Change {
                field,
                channel: one.channel_id,
                machine,
            });
        }
    }
    Ok(changes)
}

async fn check_free(
    changes: &[Change],
    vacated: &HashSet<Uuid>,
    drivers: &Drivers,
) -> laravel::Result<()> {
    for change in changes {
        let Some(machine) = &change.machine else {
            continue;
        };
        if let Some(open) = Fitting::open_for_machine(machine.id).await?
            && !vacated.contains(&open.channel_id)
        {
            let field = change.field.clone();
            return Err(machine_taken(machine, open.channel_id, drivers, field).await?);
        }
    }
    Ok(())
}
