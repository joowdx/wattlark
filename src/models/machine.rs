use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::models::{ApplianceProfile, Shop};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MachineKind {
    Washer,
    Dryer,
}

#[model]
pub struct Machine {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub name: String,
    pub kind: MachineKind,
    #[default]
    pub active: bool,
    pub profile_id: Uuid,

    #[belongs_to]
    pub shop: BelongsTo<Shop>,
}

#[factory(Machine)]
pub struct MachineFactory;

impl MachineFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Machine> {
        create!(Machine {
            shop: Shop::factory(),
            name: format!("Washer {}", fake.unique().number(1..1_000_000)),
            kind: MachineKind::Washer,
            profile_id: ApplianceProfile::shipped_id("general-washer", 2),
        })
    }
}
