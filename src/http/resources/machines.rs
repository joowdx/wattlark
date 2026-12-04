use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{Assignment, Machine, MachineKind};

/// `machine = {id, shop_id, name, kind, active, device_id|null}` (001 http-api.md).
#[derive(Debug, Serialize)]
pub struct MachineResource {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub name: String,
    pub kind: MachineKind,
    pub active: bool,
    pub device_id: Option<Uuid>,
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
        }
    }

    pub async fn load(machine: Machine) -> laravel::Result<Self> {
        let open = Assignment::open_for_machine(machine.id).await?;
        Ok(Self::new(machine, open.as_slice()))
    }
}
