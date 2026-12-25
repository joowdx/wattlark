//! Machines: open, rename and retire (001 FR-004). Which meter measures a machine is
//! [`super::machine_channels`].

use laravel::model::{create, update};
use laravel::str::Uuid;
use serde_json::{Map, Value, json};

use super::{Refusal, machine_profiles};
use crate::models::{AuditAction, AuditEntity, AuditEntry, Machine, MachineKind, NewAuditEntry};
use crate::services::recorder::Recorder;
use crate::support::transaction;

#[derive(Debug, Clone)]
pub struct NewMachine {
    pub name: String,
    pub kind: MachineKind,
    /// The chosen profile; none takes the latest general one (spec 002 US5-AS1).
    pub profile_id: Option<Uuid>,
}

/// What an owner changes on a machine; `None` keeps the stored value.
#[derive(Debug, Clone, Default)]
pub struct MachineChanges {
    pub name: Option<String>,
    pub active: Option<bool>,
    pub kind: Option<MachineKind>,
    pub profile_id: Option<Uuid>,
}

pub async fn create(actor: Uuid, shop: Uuid, new: NewMachine) -> laravel::Result<Machine> {
    transaction::write(async || {
        refuse_taken_name(shop, &new.name, None).await?;
        let profile = super::machine_profiles::for_new(new.kind, new.profile_id).await?;
        let machine = create!(Machine {
            shop_id: shop,
            name: new.name.clone(),
            kind: new.kind,
            profile_id: profile.id,
        })
        .await?;
        AuditEntry::append(NewAuditEntry {
            actor: Some(actor),
            shop: Some(shop),
            entity: AuditEntity::Machine,
            entity_id: machine.id,
            action: AuditAction::Create,
            data: json!({
                "name": machine.name,
                "kind": machine.kind,
                "profile_id": machine.profile_id,
            }),
        })
        .await?;
        Ok(machine)
    })
    .await
}

pub async fn update(
    actor: Uuid,
    machine: Machine,
    changes: MachineChanges,
) -> laravel::Result<Machine> {
    let MachineChanges { name, active, .. } = changes;
    transaction::write(async || {
        if let Some(n) = &name {
            refuse_taken_name(machine.shop_id, n, Some(machine.id)).await?;
        }
        update!(Machine::query().filter(Machine::id.eq(machine.id)) {
            name: name.clone().unwrap_or_else(|| machine.name.clone()),
            active: active.unwrap_or(machine.active),
        })
        .await?;
        let mut data = Map::new();
        if let Some(n) = &name {
            data.insert("name".into(), json!(n));
        }
        if let Some(a) = active {
            data.insert("active".into(), json!(a));
        }
        AuditEntry::append(NewAuditEntry {
            actor: Some(actor),
            shop: Some(machine.shop_id),
            entity: AuditEntity::Machine,
            entity_id: machine.id,
            action: AuditAction::Update,
            data: Value::Object(data),
        })
        .await?;
        Ok(Machine::find(machine.id)
            .await?
            .expect("updated in this transaction"))
    })
    .await
}

/// Name and use first, then kind and profile through [`machine_profiles::change`], so a refused
/// profile leaves the rest saved.
pub async fn save(
    actor: Uuid,
    machine: Machine,
    changes: MachineChanges,
    recorder: &Recorder,
) -> laravel::Result<Machine> {
    let (kind, profile) = (changes.kind, changes.profile_id);
    let machine = if changes.name.is_some() || changes.active.is_some() {
        update(actor, machine, changes).await?
    } else {
        machine
    };
    if kind.is_none() && profile.is_none() {
        return Ok(machine);
    }
    machine_profiles::change(actor, machine, kind, profile, recorder).await
}

async fn refuse_taken_name(shop: Uuid, name: &str, except: Option<Uuid>) -> laravel::Result<()> {
    let taken = Machine::query()
        .filter(Machine::shop_id.eq(shop))
        .filter(Machine::name.eq(name.to_owned()))
        .first()
        .await?
        .is_some_and(|other| Some(other.id) != except);
    if taken {
        return Err(Refusal::conflict(
            "name_taken",
            "name",
            "a machine with this name exists in this shop",
        ));
    }
    Ok(())
}
