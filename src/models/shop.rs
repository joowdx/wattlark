use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;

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
