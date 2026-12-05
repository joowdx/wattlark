//! Machines: open, rename and retire (001 FR-004). Which plug measures a machine is
//! [`super::machine_plugs`].

use laravel::db;
use laravel::model::{create, update};
use laravel::str::Uuid;
use serde_json::{Map, Value, json};

use super::Refusal;
use crate::models::{
    ApplianceProfile, AuditAction, AuditEntity, AuditEntry, Machine, MachineKind, NewAuditEntry,
};

#[derive(Debug, Clone)]
pub struct NewMachine {
    pub name: String,
    pub kind: MachineKind,
}

/// What an owner changes on a machine; `None` keeps the stored value.
#[derive(Debug, Clone, Default)]
pub struct MachineChanges {
    pub name: Option<String>,
    pub active: Option<bool>,
}

pub async fn create(actor: Uuid, shop: Uuid, new: NewMachine) -> laravel::Result<Machine> {
    db::transaction(async |_| {
        refuse_taken_name(shop, &new.name, None).await?;
        let profile = ApplianceProfile::latest_general(new.kind).await?;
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
    let MachineChanges { name, active } = changes;
    db::transaction(async |_| {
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
