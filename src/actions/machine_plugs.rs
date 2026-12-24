//! Which plug measures a machine (001 FR-004). An assignment is a dated row: changing it closes
//! the open row and opens a new one, so past readings keep the machine they were taken for.

use laravel::model::{create, update};
use laravel::str::Uuid;
use serde_json::{Map, Value, json};

use super::Refusal;
use crate::models::{
    Assignment, AuditAction, AuditEntity, AuditEntry, Machine, NewAuditEntry, Plug,
};
use crate::services::recorder::Recorder;
use crate::support::transaction;

/// Fits `plug` to the machine or takes its plug off with `None`; with `move_it`, a plug held by
/// another machine is taken off there first instead of being refused.
pub async fn change(
    actor: Uuid,
    machine: &Machine,
    plug: Option<Uuid>,
    move_it: bool,
    now_ms: i64,
    recorder: &Recorder,
) -> laravel::Result<()> {
    match plug {
        Some(plug) if move_it => move_to(actor, machine, plug, now_ms, recorder).await,
        plug => set(actor, machine, plug, now_ms, recorder).await,
    }
}

/// Fits `plug` to the machine, or takes its plug off with `None`. A plug fitted to another
/// machine is refused; the machine's previous plug is replaced.
pub async fn set(
    actor: Uuid,
    machine: &Machine,
    plug: Option<Uuid>,
    now_ms: i64,
    recorder: &Recorder,
) -> laravel::Result<()> {
    let touched = transaction::write(async || match plug {
        Some(plug) => assign(actor, machine, plug, now_ms).await,
        None => unassign(actor, machine, now_ms).await,
    })
    .await?;
    reload(touched, recorder).await
}

/// Fits `plug` to the machine, taking it off the machine that holds it first: two audit
/// entries, undone together if the fitting is refused.
async fn move_to(
    actor: Uuid,
    machine: &Machine,
    plug: Uuid,
    now_ms: i64,
    recorder: &Recorder,
) -> laravel::Result<()> {
    let touched = transaction::write(async || {
        let mut touched = Vec::new();
        if let Some(open) = Assignment::open_for_plug(plug).await?
            && open.machine_id != machine.id
            && let Some(holder) = Machine::find(open.machine_id).await?
        {
            touched.extend(unassign(actor, &holder, now_ms).await?);
        }
        touched.extend(assign(actor, machine, plug, now_ms).await?);
        Ok(touched)
    })
    .await?;
    reload(touched, recorder).await
}

async fn reload(mut touched: Vec<Uuid>, recorder: &Recorder) -> laravel::Result<()> {
    touched.sort_unstable();
    touched.dedup();
    for plug in touched {
        recorder.reload(plug).await?;
    }
    Ok(())
}

/// Opens an assignment inside the caller's transaction; returns the plugs whose machine changed.
pub async fn assign(
    actor: Uuid,
    machine: &Machine,
    plug: Uuid,
    now_ms: i64,
) -> laravel::Result<Vec<Uuid>> {
    let found = Plug::find(plug).await?;
    let Some(found) = found else {
        return Err(Refusal::invalid("device_id", "no such device"));
    };
    if found.shop_id != machine.shop_id {
        return Err(Refusal::invalid(
            "device_id",
            "the device belongs to another shop",
        ));
    }
    if let Some(open) = Assignment::open_for_plug(plug).await? {
        if open.machine_id == machine.id {
            return Ok(vec![]);
        }
        let holder = Machine::find(open.machine_id).await?.map(|m| m.name);
        return Err(Refusal::conflict(
            "device_assigned_elsewhere",
            "device_id",
            format!(
                "This plug is on {}. Take it off there first, or choose it again and confirm the move.",
                holder.as_deref().unwrap_or("another machine")
            ),
        ));
    }
    let (row, replaced) = fit(machine, plug, now_ms).await?;
    let mut data = Map::new();
    let mut touched = vec![plug];
    if let Some(old) = replaced {
        touched.push(old);
        data.insert("replaced_device_id".into(), json!(old));
    }
    data.insert("machine_id".into(), json!(machine.id));
    data.insert("device_id".into(), json!(plug));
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

/// Opens the machine's assignment to `plug`, closing the one it replaces; returns the new row
/// and the replaced plug. The caller checks the plug and writes the audit entry.
pub(super) async fn fit(
    machine: &Machine,
    plug: Uuid,
    now_ms: i64,
) -> laravel::Result<(Uuid, Option<Uuid>)> {
    let replaced = match Assignment::open_for_machine(machine.id).await? {
        Some(old) => {
            close(old.id, now_ms).await?;
            Some(old.device_id)
        }
        None => None,
    };
    let row = create!(Assignment {
        shop_id: machine.shop_id,
        machine_id: machine.id,
        device_id: plug,
        from_ms: now_ms,
    })
    .await?;
    Ok((row.id, replaced))
}

async fn unassign(actor: Uuid, machine: &Machine, now_ms: i64) -> laravel::Result<Vec<Uuid>> {
    let Some(open) = Assignment::open_for_machine(machine.id).await? else {
        return Ok(vec![]);
    };
    close(open.id, now_ms).await?;
    let data = json!({ "machine_id": machine.id, "device_id": open.device_id });
    audit(actor, machine, open.id, AuditAction::Unassign, data).await?;
    Ok(vec![open.device_id])
}

async fn close(row: Uuid, now_ms: i64) -> laravel::Result<()> {
    update!(Assignment::query().filter(Assignment::id.eq(row)) { to_ms: Some(now_ms) }).await?;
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
