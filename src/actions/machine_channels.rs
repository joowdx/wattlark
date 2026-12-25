//! Which meter measures a machine (001 FR-004). An assignment is a dated row: changing it closes
//! the open row and opens a new one, so past readings keep the machine they were taken for.

use laravel::model::{create, update};
use laravel::str::Uuid;
use serde_json::{Map, Value, json};

use super::Refusal;
use crate::models::{AuditAction, AuditEntity, AuditEntry, Fitting, Machine, Meter, NewAuditEntry};
use crate::services::recorder::Recorder;
use crate::support::transaction;

/// Fits `meter` to the machine or takes its meter off with `None`; with `move_it`, a meter held by
/// another machine is taken off there first instead of being refused.
pub async fn change(
    actor: Uuid,
    machine: &Machine,
    meter: Option<Uuid>,
    move_it: bool,
    now_ms: i64,
    recorder: &Recorder,
) -> laravel::Result<()> {
    match meter {
        Some(meter) if move_it => move_to(actor, machine, meter, now_ms, recorder).await,
        meter => set(actor, machine, meter, now_ms, recorder).await,
    }
}

/// Fits `meter` to the machine, or takes its meter off with `None`. A meter fitted to another
/// machine is refused; the machine's previous meter is replaced.
pub async fn set(
    actor: Uuid,
    machine: &Machine,
    meter: Option<Uuid>,
    now_ms: i64,
    recorder: &Recorder,
) -> laravel::Result<()> {
    let touched = transaction::write(async || match meter {
        Some(meter) => assign(actor, machine, meter, now_ms).await,
        None => unassign(actor, machine, now_ms).await,
    })
    .await?;
    reload(touched, recorder).await
}

/// Fits `meter` to the machine, taking it off the machine that holds it first: two audit
/// entries, undone together if the fitting is refused.
async fn move_to(
    actor: Uuid,
    machine: &Machine,
    meter: Uuid,
    now_ms: i64,
    recorder: &Recorder,
) -> laravel::Result<()> {
    let touched = transaction::write(async || {
        let mut touched = Vec::new();
        if let Some(open) = Fitting::open_for_meter(meter).await?
            && open.machine_id != machine.id
            && let Some(holder) = Machine::find(open.machine_id).await?
        {
            touched.extend(unassign(actor, &holder, now_ms).await?);
        }
        touched.extend(assign(actor, machine, meter, now_ms).await?);
        Ok(touched)
    })
    .await?;
    reload(touched, recorder).await
}

async fn reload(mut touched: Vec<Uuid>, recorder: &Recorder) -> laravel::Result<()> {
    touched.sort_unstable();
    touched.dedup();
    for meter in touched {
        recorder.reload(meter).await?;
    }
    Ok(())
}

/// Opens an assignment inside the caller's transaction; returns the meters whose machine changed.
pub async fn assign(
    actor: Uuid,
    machine: &Machine,
    meter: Uuid,
    now_ms: i64,
) -> laravel::Result<Vec<Uuid>> {
    let found = Meter::find(meter).await?;
    let Some(found) = found else {
        return Err(Refusal::invalid("device_id", "no such device"));
    };
    if found.shop_id != machine.shop_id {
        return Err(Refusal::invalid(
            "device_id",
            "the meter belongs to another shop",
        ));
    }
    if let Some(open) = Fitting::open_for_meter(meter).await? {
        if open.machine_id == machine.id {
            return Ok(vec![]);
        }
        let holder = Machine::find(open.machine_id).await?.map(|m| m.name);
        return Err(Refusal::conflict(
            "meter_assigned_elsewhere",
            "device_id",
            format!(
                "This meter is on {}. Take it off there first, or choose it again and confirm the move.",
                holder.as_deref().unwrap_or("another machine")
            ),
        ));
    }
    let (row, replaced) = fit(machine, meter, now_ms).await?;
    let mut data = Map::new();
    let mut touched = vec![meter];
    if let Some(old) = replaced {
        touched.push(old);
        data.insert("replaced_device_id".into(), json!(old));
    }
    data.insert("machine_id".into(), json!(machine.id));
    data.insert("device_id".into(), json!(meter));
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

/// Opens the machine's assignment to `meter`, closing the one it replaces; returns the new row
/// and the replaced meter. The caller checks the meter and writes the audit entry.
pub(super) async fn fit(
    machine: &Machine,
    meter: Uuid,
    now_ms: i64,
) -> laravel::Result<(Uuid, Option<Uuid>)> {
    let replaced = match Fitting::open_for_machine(machine.id).await? {
        Some(old) => {
            close(old.id, now_ms).await?;
            Some(old.device_id)
        }
        None => None,
    };
    let row = create!(Fitting {
        shop_id: machine.shop_id,
        machine_id: machine.id,
        device_id: meter,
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
    let data = json!({ "machine_id": machine.id, "device_id": open.device_id });
    audit(actor, machine, open.id, AuditAction::Unassign, data).await?;
    Ok(vec![open.device_id])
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
