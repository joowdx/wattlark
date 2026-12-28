use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;

use super::{AuditEntry, ItemKind};
use crate::support::Network;

#[model]
pub struct Shop {
    pub id: Uuid,
    pub name: String,
    pub time_zone: String,
    #[default]
    pub gap_threshold_s: i64,
    #[default]
    pub currency: String,
    pub created_ms: i64,
    /// The kinds of items in the owner's order, with commas; None while it was never changed (028).
    pub kind_order: Option<String>,
    /// Where the owner said that meters are too, with commas; None while there is none (022).
    pub meter_networks: Option<String>,
}

impl Shop {
    /// All kinds of items, in the order in which they are sold (028 US6).
    pub fn kinds(&self) -> Vec<ItemKind> {
        let mut kinds = ItemKind::AT_FIRST.to_vec();
        if let Some(order) = &self.kind_order {
            let place = |kind: &ItemKind| order.split(',').position(|k| k == kind.code());
            kinds.sort_by_key(place);
        }
        kinds
    }

    /// The networks that a scan searches because the owner added them (022 FR-030).
    pub fn networks(&self) -> Vec<Network> {
        let saved = self.meter_networks.iter().flat_map(|all| all.split(','));
        saved.filter_map(|network| network.parse().ok()).collect()
    }

    /// How often its own settings were changed (028 research R11). It only grows, and is right after
    /// a restart.
    pub async fn setup_revision(shop: Uuid) -> laravel::Result<i64> {
        let changes = AuditEntry::query()
            .filter(AuditEntry::entity.eq("shop"))
            .filter(AuditEntry::entity_id.eq(shop))
            .count()
            .await?;
        Ok(i64::try_from(changes)?)
    }
}

#[factory(Shop)]
pub struct ShopFactory;

impl ShopFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Shop> {
        create!(Shop {
            name: fake.unique().company(),
            time_zone: "Asia/Manila",
            created_ms: crate::support::now_ms(),
        })
    }
}
