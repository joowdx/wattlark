use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{ApplianceProfile, Assignment, Machine, MachineKind};

/// `machine = {id, shop_id, name, kind, active, device_id|null}` (001 http-api.md).
#[derive(Debug, Serialize)]
pub struct MachineResource {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub name: String,
    pub kind: MachineKind,
    pub active: bool,
    pub device_id: Option<Uuid>,
    /// The appliance profile that detects its cycles (spec 002).
    pub profile_id: Uuid,
}

/// A profile the owner can choose for a machine of its kind (spec 002 US5).
#[derive(Debug, Serialize)]
pub struct ProfileOption {
    pub id: Uuid,
    pub key: String,
    pub version: i64,
    pub kind: MachineKind,
    pub name: String,
    pub validated: bool,
}

impl From<ApplianceProfile> for ProfileOption {
    fn from(p: ApplianceProfile) -> Self {
        Self {
            id: p.id,
            key: p.key,
            version: p.version,
            kind: p.kind,
            name: p.name,
            validated: p.validated,
        }
    }
}

impl MachineResource {
    /// `open` holds the shop's open assignments; the machine's own gives its plug.
    pub fn new(machine: Machine, open: &[Assignment]) -> Self {
        let device_id = open
            .iter()
            .find(|a| a.machine_id == machine.id)
            .map(|a| a.device_id);
        Self {
            id: machine.id,
            shop_id: machine.shop_id,
            name: machine.name,
            kind: machine.kind,
            active: machine.active,
            device_id,
            profile_id: machine.profile_id,
        }
    }

    pub async fn load(machine: Machine) -> laravel::Result<Self> {
        let open = Assignment::open_for_machine(machine.id).await?;
        Ok(Self::new(machine, open.as_slice()))
    }
}
