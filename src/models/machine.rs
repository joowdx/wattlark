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

impl MachineKind {
    /// Where a machine called `name` stands in every list: the washers, then the dryers, each A to Z
    /// (019 FR-031).
    pub fn place(self, name: &str) -> (bool, String) {
        (self == Self::Dryer, name.to_lowercase())
    }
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

impl Machine {
    /// The shop's machines in the order of every list, those out of use too.
    pub async fn listed(shop: Uuid) -> laravel::Result<Vec<Self>> {
        let mut machines = Self::query().filter(Self::shop_id.eq(shop)).get().await?;
        machines.sort_by_cached_key(|m| m.kind.place(&m.name));
        Ok(machines)
    }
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
