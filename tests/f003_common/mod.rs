//! What the 003 tests share: a `PHP` shop with its owner, attendants `ana` and `ben`, an
//! attendant of another shop, the price list Wash 60.00 / Dry 50.00 / Detergent 15.00, and one
//! active washer and dryer.
#![allow(dead_code)]

use app::models::{
    ApplianceProfile, CatalogueItem, ItemKind, LineSpec, Machine, MachineKind, Sale, Shift, Shop,
    User,
};

pub struct Pos {
    pub shop: Shop,
    pub owner: User,
    pub ana: User,
    pub ben: User,
    /// An attendant of a second shop.
    pub stranger: User,
    pub other_shop: Shop,
    pub wash: CatalogueItem,
    pub dry: CatalogueItem,
    pub detergent: CatalogueItem,
    pub washer: Machine,
    pub dryer: Machine,
}

pub async fn pos() -> Pos {
    let owner = User::factory()
        .state(|u, _| u.username("owner"))
        .create()
        .await
        .unwrap();
    let shop = Shop::factory().create().await.unwrap();
    let other_shop = Shop::factory().create().await.unwrap();
    let attendant = |name: &'static str, shop: &Shop| {
        User::factory()
            .attendant(shop.id)
            .state(move |u, _| u.username(name))
            .create()
    };
    let item = |name: &'static str, kind: ItemKind, price: i64| {
        CatalogueItem::factory()
            .recycle(&shop)
            .state(move |i, _| i.name(name).kind(kind))
            .priced(price, owner.id)
            .create()
    };
    let washer = Machine::factory()
        .recycle(&shop)
        .state(|m, _| m.name("Washer 1"))
        .create()
        .await
        .unwrap();
    let dryer = Machine::factory()
        .recycle(&shop)
        .state(|m, _| {
            m.name("Dryer 1")
                .kind(MachineKind::Dryer)
                .profile_id(ApplianceProfile::shipped_id("general-dryer", 1))
        })
        .create()
        .await
        .unwrap();
    Pos {
        ana: attendant("ana", &shop).await.unwrap(),
        ben: attendant("ben", &shop).await.unwrap(),
        stranger: attendant("cora", &other_shop).await.unwrap(),
        wash: item("Wash", ItemKind::Washer, 6_000).await.unwrap(),
        dry: item("Dry", ItemKind::Dryer, 5_000).await.unwrap(),
        detergent: item("Detergent", ItemKind::Other, 1_500).await.unwrap(),
        washer,
        dryer,
        shop,
        other_shop,
        owner,
    }
}

pub async fn count(table: &str) -> i64 {
    laravel::db::default_connection()
        .unwrap()
        .query(laravel::db::sqlx::AssertSqlSafe(format!(
            "SELECT count(*) FROM {table}"
        )))
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap_or(0)
}

impl Pos {
    pub fn path(&self, rest: &str) -> String {
        format!("/shops/{}{rest}", self.shop.id)
    }
}

/// A sale of one `item` at `unit_price_minor`, stored directly in an open shift of the owner's.
pub async fn past_sale(p: &Pos, item: &CatalogueItem, unit_price_minor: i64) -> Sale {
    let shift = Shift::factory()
        .recycle(&p.shop)
        .recycle(&p.owner)
        .create()
        .await
        .unwrap();
    let line = LineSpec {
        item_id: item.id,
        item_name: item.name.clone(),
        item_kind: item.kind,
        machine_id: match item.kind {
            ItemKind::Washer => Some(p.washer.id),
            ItemKind::Dryer => Some(p.dryer.id),
            ItemKind::Other => None,
        },
        quantity: 1,
        unit_price_minor,
    };
    Sale::factory()
        .recycle(&p.shop)
        .recycle(&shift)
        .recycle(&p.owner)
        .lines(vec![line])
        .create()
        .await
        .unwrap()
}
