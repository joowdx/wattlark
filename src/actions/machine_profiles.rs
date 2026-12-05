//! Which appliance profile detects a machine's cycles (spec 002 US5). A change applies from the
//! machine's next activity: an open cycle keeps the profile it started on (US5-AS3).

use laravel::db;
use laravel::model::update;
use laravel::str::Uuid;
use serde_json::json;

use super::Refusal;
use crate::models::{
    ApplianceProfile, Assignment, AuditAction, AuditEntity, AuditEntry, Machine, MachineKind,
    NewAuditEntry,
};
use crate::services::recorder::Recorder;

/// The profile a machine of `kind` is created with: the chosen one, or the latest general one.
pub async fn for_new(kind: MachineKind, chosen: Option<Uuid>) -> laravel::Result<ApplianceProfile> {
    match chosen {
        Some(id) => matching(kind, id).await,
        None => ApplianceProfile::latest_general(kind).await,
    }
}

/// Moves the machine to `profile` and tells its plug's poller.
pub async fn change(
    actor: Uuid,
    machine: Machine,
    profile: Uuid,
    recorder: &Recorder,
) -> laravel::Result<Machine> {
    if machine.profile_id == profile {
        return Ok(machine);
    }
    let to = matching(machine.kind, profile).await?;
    let machine = db::transaction(async |_| {
        update!(Machine::query().filter(Machine::id.eq(machine.id)) {
            profile_id: to.id,
        })
        .await?;
        AuditEntry::append(NewAuditEntry {
            actor: Some(actor),
            shop: Some(machine.shop_id),
            entity: AuditEntity::Profile,
            entity_id: to.id,
            action: AuditAction::Update,
            data: json!({
                "machine_id": machine.id,
                "from": machine.profile_id,
                "to": to.id,
            }),
        })
        .await?;
        Ok(Machine::find(machine.id)
            .await?
            .expect("updated in this transaction"))
    })
    .await?;
    if let Some(plug) = Assignment::open_for_machine(machine.id)
        .await?
        .map(|a| a.device_id)
    {
        recorder.reload(plug).await?;
    }
    Ok(machine)
}

async fn matching(kind: MachineKind, id: Uuid) -> laravel::Result<ApplianceProfile> {
    match ApplianceProfile::find_by_id(id).await? {
        Some(p) if p.kind == kind => Ok(p),
        Some(_) => Err(Refusal::invalid(
            "profile_id",
            "This profile is for another kind of machine.",
        )),
        None => Err(Refusal::invalid("profile_id", "No such profile.")),
    }
}
