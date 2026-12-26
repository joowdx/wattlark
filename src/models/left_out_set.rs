//! What a package leaves out of what its parts use (027 research R3): sets, each from a time on, as
//! with `UseSet`. What no set names is used.

use std::cmp::Reverse;
use std::collections::HashMap;

use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;

use crate::models::{CatalogueItem, ItemKind, Shop, User};

#[model]
pub struct LeftOutSet {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub package_id: Uuid,
    pub from_ms: i64,
    pub set_by: Uuid,

    #[belongs_to]
    pub shop: BelongsTo<Shop>,
    #[belongs_to(foreign_key = "package_id")]
    pub package: BelongsTo<CatalogueItem>,
    #[belongs_to(foreign_key = "set_by")]
    pub setter: BelongsTo<User>,
}

/// Its key is the whole row.
#[model]
pub struct LeftOutItem {
    #[key]
    pub set_id: Uuid,
    pub item_id: Uuid,
    pub product_id: Uuid,
    pub shop_id: Uuid,
}

/// In the package, `part` does not use `product`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Out {
    /// The item of a part, or a pick.
    pub part: Uuid,
    pub product: Uuid,
}

/// What a package leaves out from one time on, in one order whatever the owner's.
#[derive(Clone, Debug)]
pub struct LeftOut {
    pub set: LeftOutSet,
    pub items: Vec<Out>,
}

impl LeftOut {
    /// The sets of each of `packages`, the newest first.
    pub async fn of(
        packages: impl IntoIterator<Item = Uuid>,
    ) -> laravel::Result<HashMap<Uuid, Vec<Self>>> {
        let sets = LeftOutSet::query().filter(LeftOutSet::package_id.is_in(packages));
        Self::gathered(sets.get().await?).await
    }

    /// The sets of every package of every shop, the newest first.
    pub async fn all() -> laravel::Result<HashMap<Uuid, Vec<Self>>> {
        Self::gathered(LeftOutSet::query().get().await?).await
    }

    /// What each of `packages` leaves out now.
    pub async fn present(
        packages: impl IntoIterator<Item = Uuid>,
    ) -> laravel::Result<HashMap<Uuid, Self>> {
        Self::at(packages, i64::MAX).await
    }

    /// What each of `packages` left out at `ms`: the last set that began by then.
    pub async fn at(
        packages: impl IntoIterator<Item = Uuid>,
        ms: i64,
    ) -> laravel::Result<HashMap<Uuid, Self>> {
        let then = |(package, sets): (Uuid, Vec<Self>)| {
            let mut sets = sets.into_iter();
            Some((package, sets.find(|out| out.set.from_ms <= ms)?))
        };
        let sets = Self::of(packages).await?.into_iter();
        Ok(sets.filter_map(then).collect())
    }

    async fn gathered(mut sets: Vec<LeftOutSet>) -> laravel::Result<HashMap<Uuid, Vec<Self>>> {
        let items = LeftOutItem::query()
            .filter(LeftOutItem::set_id.is_in(sets.iter().map(|set| set.id)))
            .order_by(LeftOutItem::item_id)
            .order_by(LeftOutItem::product_id);
        let mut of_set: HashMap<Uuid, Vec<Out>> = HashMap::new();
        for item in items.get().await? {
            of_set.entry(item.set_id).or_default().push(Out {
                part: item.item_id,
                product: item.product_id,
            });
        }
        sets.sort_by_key(|set| Reverse((set.from_ms, set.id)));
        let mut of_package: HashMap<Uuid, Vec<Self>> = HashMap::new();
        for set in sets {
            let items = of_set.remove(&set.id).unwrap_or_default();
            let sets = of_package.entry(set.package_id).or_default();
            sets.push(Self { set, items });
        }
        Ok(of_package)
    }
}

#[factory(LeftOutSet)]
pub struct LeftOutSetFactory;

impl LeftOutSetFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<LeftOutSet> {
        create!(LeftOutSet {
            shop: Shop::factory(),
            package: CatalogueItem::factory().of(ItemKind::Package),
            from_ms: crate::support::now_ms(),
            setter: User::factory(),
        })
    }

    /// Leaves `product` out of `part`.
    pub fn without(self, part: Uuid, product: Uuid) -> Self {
        self.after_creating(move |set| async move {
            create!(LeftOutItem {
                set_id: set.id,
                item_id: part,
                product_id: product,
                shop_id: set.shop_id,
            })
            .await?;
            Ok(())
        })
    }
}
