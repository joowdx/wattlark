use laravel::http::Created;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::Sometimes;

use crate::actions::machines::{self, MachineChanges, NewMachine};
use crate::http::resources::MachineResource;
use crate::models::{Assignment, Machine, MachineKind, Shop, User};
use crate::services::recorder::Recorder;

#[laravel::input]
#[validate(authenticated)]
pub struct StoreMachine {
    #[validate(required, max_length(100))]
    pub name: String,
    pub kind: MachineKind,
    /// Spec 002 US5-AS1: none takes the latest general profile.
    #[serde(default)]
    pub profile_id: Option<Uuid>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateMachine {
    #[validate(required, max_length(100))]
    pub name: Sometimes<String>,
    pub active: Sometimes<bool>,
    pub kind: Sometimes<MachineKind>,
    pub profile_id: Sometimes<Uuid>,
}

impl UpdateMachine {
    pub fn changes(&self) -> MachineChanges {
        MachineChanges {
            name: self.name.present().cloned(),
            active: self.active.present().copied(),
            kind: self.kind.present().copied(),
            profile_id: self.profile_id.present().copied(),
        }
    }
}

pub async fn index(
    _: Authenticated<User>,
    shop: Shop,
) -> laravel::Result<Json<Vec<MachineResource>>> {
    let machines = Machine::query()
        .filter(Machine::shop_id.eq(shop.id))
        .order_by(Machine::name)
        .get()
        .await?;
    let open = Assignment::open_in_shop(shop.id).await?;
    let list = machines
        .into_iter()
        .map(|m| MachineResource::new(m, &open))
        .collect();
    Ok(Json(list))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    shop: Shop,
    Valid(input): Valid<StoreMachine>,
) -> laravel::Result<Created<MachineResource>> {
    let new = NewMachine {
        name: input.name,
        kind: input.kind,
        profile_id: input.profile_id,
    };
    let machine = machines::create(user.id, shop.id, new).await?;
    Ok(Created(MachineResource::load(machine).await?))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    machine: Machine,
    recorder: Inject<Recorder>,
    Valid(input): Valid<UpdateMachine>,
) -> laravel::Result<Json<MachineResource>> {
    let machine = machines::save(user.id, machine, input.changes(), &recorder).await?;
    Ok(Json(MachineResource::load(machine).await?))
}
