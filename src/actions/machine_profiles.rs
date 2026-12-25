//! Which appliance profile detects a machine's cycles, and so which kind of machine it is
//! (spec 002 US5). A change applies from the
//! machine's next activity: an open cycle keeps the profile it started on (US5-AS3).

use laravel::model::update;
use laravel::str::Uuid;
use serde_json::json;

use super::{Refusal, machine_channels};
use crate::models::{
    ApplianceProfile, AuditAction, AuditEntity, AuditEntry, Fitting, Machine, MachineKind,
    NewAuditEntry,
};
use crate::services::recorder::Recorder;
use crate::support::transaction;

/// The profile a machine of `kind` is created with: the chosen one, or the latest general one.
pub async fn for_new(kind: MachineKind, chosen: Option<Uuid>) -> laravel::Result<ApplianceProfile> {
    match chosen {
        Some(id) => matching(kind, id).await,
        None => ApplianceProfile::latest_general(kind).await,
    }
}

/// Moves the machine to `profile`, or to another `kind` of machine (one set up as the wrong
/// kind) with the chosen profile or that kind's latest general one, and tells its meter's poller.
pub async fn change(
    actor: Uuid,
    machine: Machine,
    kind: Option<MachineKind>,
    profile: Option<Uuid>,
    recorder: &Recorder,
) -> laravel::Result<Machine> {
    let kind = kind.unwrap_or(machine.kind);
    if kind == machine.kind && profile.is_none_or(|p| p == machine.profile_id) {
        return Ok(machine);
    }
    let to = if kind == machine.kind {
        matching(kind, profile.unwrap_or(machine.profile_id)).await?
    } else {
        for_new(kind, profile).await?
    };
    let machine = transaction::write(async || {
        update!(Machine::query().filter(Machine::id.eq(machine.id)) {
            kind: kind,
            profile_id: to.id,
        })
        .await?;
        let mut data = json!({
            "machine_id": machine.id,
            "from": machine.profile_id,
            "to": to.id,
        });
        if kind != machine.kind {
            data["kind"] = json!({ "from": machine.kind, "to": kind });
        }
        AuditEntry::append(NewAuditEntry {
            actor: Some(actor),
            shop: Some(machine.shop_id),
            entity: AuditEntity::Profile,
            entity_id: to.id,
            action: AuditAction::Update,
            data,
        })
        .await?;
        Ok(Machine::find(machine.id)
            .await?
            .expect("updated in this transaction"))
    })
    .await?;
    if let Some(on) = Fitting::open_for_machine(machine.id).await? {
        machine_channels::reload(&[on.channel_id], recorder).await?;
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
