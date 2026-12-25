//! Which channel of a meter measures a machine (001 FR-004, 022 FR-026). An assignment is a dated row: changing it closes
//! the open row and opens a new one, so past readings keep the machine they were taken for.

use laravel::model::{create, update};
use laravel::str::Uuid;
use serde_json::{Map, Value, json};

use super::Refusal;
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, Fitting, Machine, MeterChannel, NewAuditEntry,
};
use crate::services::recorder::Recorder;
use crate::support::transaction;

/// Fits `channel` to the machine or takes its meter off with `None`; with `move_it`, a meter held by
/// another machine is taken off there first instead of being refused.
pub async fn change(
    actor: Uuid,
    machine: &Machine,
    channel: Option<Uuid>,
    move_it: bool,
    now_ms: i64,
    recorder: &Recorder,
) -> laravel::Result<()> {
    match channel {
        Some(channel) if move_it => move_to(actor, machine, channel, now_ms, recorder).await,
        channel => set(actor, machine, channel, now_ms, recorder).await,
    }
}

/// Fits `channel` to the machine, or takes its meter off with `None`. A meter fitted to another
/// machine is refused; the machine's previous meter is replaced.
pub async fn set(
    actor: Uuid,
    machine: &Machine,
    channel: Option<Uuid>,
    now_ms: i64,
    recorder: &Recorder,
) -> laravel::Result<()> {
    let touched = transaction::write(async || match channel {
        Some(channel) => assign(actor, machine, channel, now_ms).await,
        None => unassign(actor, machine, now_ms).await,
    })
    .await?;
    reload(&touched, recorder).await
}

/// Fits `channel` to the machine, taking it off the machine that holds it first: two audit
/// entries, undone together if the fitting is refused.
async fn move_to(
    actor: Uuid,
    machine: &Machine,
    channel: Uuid,
    now_ms: i64,
    recorder: &Recorder,
) -> laravel::Result<()> {
    let touched = transaction::write(async || {
        let mut touched = Vec::new();
        if let Some(open) = Fitting::open_for_channel(channel).await?
            && open.machine_id != machine.id
            && let Some(holder) = Machine::find(open.machine_id).await?
        {
            touched.extend(unassign(actor, &holder, now_ms).await?);
        }
        touched.extend(assign(actor, machine, channel, now_ms).await?);
        Ok(touched)
    })
    .await?;
    reload(&touched, recorder).await
}

/// Reloads the meters of these channels, whose machine changed.
pub(super) async fn reload(channels: &[Uuid], recorder: &Recorder) -> laravel::Result<()> {
    for meter in MeterChannel::meters_of(channels).await? {
        recorder.reload(meter).await?;
    }
    Ok(())
}

/// Opens an assignment inside the caller's transaction; returns the channels whose machine changed.
pub async fn assign(
    actor: Uuid,
    machine: &Machine,
    channel: Uuid,
    now_ms: i64,
) -> laravel::Result<Vec<Uuid>> {
    let found = MeterChannel::find(channel).await?;
    let Some(found) = found else {
        return Err(Refusal::invalid("channel_id", "no such device"));
    };
    if found.shop_id != machine.shop_id {
        return Err(Refusal::invalid(
            "channel_id",
            "the meter belongs to another shop",
        ));
    }
    if let Some(open) = Fitting::open_for_channel(channel).await? {
        if open.machine_id == machine.id {
            return Ok(vec![]);
        }
        let holder = Machine::find(open.machine_id).await?.map(|m| m.name);
        return Err(Refusal::conflict(
            "meter_assigned_elsewhere",
            "channel_id",
            format!(
                "This meter is on {}. Take it off there first, or choose it again and confirm the move.",
                holder.as_deref().unwrap_or("another machine")
            ),
        ));
    }
    let (row, replaced) = fit(machine, channel, now_ms).await?;
    let mut data = Map::new();
    let mut touched = vec![channel];
    if let Some(old) = replaced {
        touched.push(old);
        data.insert("replaced_channel_id".into(), json!(old));
    }
    data.insert("machine_id".into(), json!(machine.id));
    data.insert("channel_id".into(), json!(channel));
    audit(
        actor,
        machine,
        row,
        AuditAction::Assign,
        Value::Object(data),
    )
    .await?;
    Ok(touched)
}

/// Opens the machine's assignment to `channel`, closing the one it replaces; returns the new row
/// and the replaced channel. The caller checks the channel and writes the audit entry.
pub(super) async fn fit(
    machine: &Machine,
    channel: Uuid,
    now_ms: i64,
) -> laravel::Result<(Uuid, Option<Uuid>)> {
    let replaced = match Fitting::open_for_machine(machine.id).await? {
        Some(old) => {
            close(old.id, now_ms).await?;
            Some(old.channel_id)
        }
        None => None,
    };
    let row = create!(Fitting {
        shop_id: machine.shop_id,
        machine_id: machine.id,
        channel_id: channel,
        from_ms: now_ms,
    })
    .await?;
    Ok((row.id, replaced))
}

async fn unassign(actor: Uuid, machine: &Machine, now_ms: i64) -> laravel::Result<Vec<Uuid>> {
    let Some(open) = Fitting::open_for_machine(machine.id).await? else {
        return Ok(vec![]);
    };
    close(open.id, now_ms).await?;
    let data = json!({ "machine_id": machine.id, "channel_id": open.channel_id });
    audit(actor, machine, open.id, AuditAction::Unassign, data).await?;
    Ok(vec![open.channel_id])
}

async fn close(row: Uuid, now_ms: i64) -> laravel::Result<()> {
    update!(Fitting::query().filter(Fitting::id.eq(row)) { to_ms: Some(now_ms) }).await?;
    Ok(())
}

async fn audit(
    actor: Uuid,
    machine: &Machine,
    row: Uuid,
    action: AuditAction,
    data: Value,
) -> laravel::Result<()> {
    AuditEntry::append(NewAuditEntry {
        actor: Some(actor),
        shop: Some(machine.shop_id),
        entity: AuditEntity::Assignment,
        entity_id: row,
        action,
        data,
    })
    .await
    .map(drop)
}
