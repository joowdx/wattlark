//! What is in a package (018 research R3): sets of parts, each from a time on. The newest set is
//! the present one, as with `ItemPrice`.

use std::collections::HashMap;

use laravel::model::model;
use laravel::str::Uuid;

/// One part: a fixed item, or a choice of products with a name.
#[model]
pub struct PackagePart {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub package_id: Uuid,
    pub from_ms: i64,
    pub part_no: i64,
    /// In one package.
    pub quantity: i64,
    /// Of a choice; None for a fixed part.
    pub name: Option<String>,
    pub set_by: Uuid,
}

/// The item of a fixed part, or one of the products of a choice.
#[model]
pub struct PackagePartItem {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub part_id: Uuid,
    pub item_id: Uuid,
    /// What a choice starts with; also the item of a fixed part.
    pub usual: bool,
}

/// All parts of a package from one time on, in the owner's order.
#[derive(Clone, Debug)]
pub struct PartSet {
    pub parts: Vec<SetPart>,
}

#[derive(Clone, Debug)]
pub struct SetPart {
    pub part: PackagePart,
    pub items: Vec<PackagePartItem>,
}

impl SetPart {
    pub fn has(&self, item: Uuid) -> bool {
        self.items.iter().any(|i| i.item_id == item)
    }

    pub fn usual(&self) -> Option<Uuid> {
        self.items.iter().find(|i| i.usual).map(|i| i.item_id)
    }
}

impl PartSet {
    /// The sets of each of `packages`, the newest first.
    pub async fn of(
        packages: impl IntoIterator<Item = Uuid>,
    ) -> laravel::Result<HashMap<Uuid, Vec<Self>>> {
        let parts = PackagePart::query().filter(PackagePart::package_id.is_in(packages));
        Self::gathered(parts.get().await?).await
    }

    /// The sets of every package of every shop, the newest first.
    pub async fn all() -> laravel::Result<HashMap<Uuid, Vec<Self>>> {
        Self::gathered(PackagePart::query().get().await?).await
    }

    /// What is in each of `packages` now.
    pub async fn present(
        packages: impl IntoIterator<Item = Uuid>,
    ) -> laravel::Result<HashMap<Uuid, Self>> {
        let sets = Self::of(packages).await?.into_iter();
        let newest = |(package, sets): (Uuid, Vec<Self>)| Some((package, sets.into_iter().next()?));
        Ok(sets.filter_map(newest).collect())
    }

    pub fn from_ms(&self) -> i64 {
        self.parts.first().map_or(0, |p| p.part.from_ms)
    }

    pub fn has(&self, item: Uuid) -> bool {
        self.parts.iter().any(|p| p.has(item))
    }

    pub fn item_ids(&self) -> impl Iterator<Item = Uuid> {
        let items = self.parts.iter().flat_map(|p| &p.items);
        items.map(|i| i.item_id)
    }

    /// `1 × Wash, 1 × Detergent (Ariel, Surf or Tide)`, with the names of `names`.
    pub fn in_words(&self, names: &HashMap<Uuid, String>) -> String {
        let part = |part: &SetPart| {
            let items = part.items.iter().filter_map(|i| names.get(&i.item_id));
            let mut items: Vec<&str> = items.map(String::as_str).collect();
            items.sort_unstable();
            let items = listed(&items, "or");
            match &part.part.name {
                Some(choice) => format!("{} × {choice} ({items})", part.part.quantity),
                None => format!("{} × {items}", part.part.quantity),
            }
        };
        let parts: Vec<String> = self.parts.iter().map(part).collect();
        parts.join(", ")
    }

    async fn gathered(mut parts: Vec<PackagePart>) -> laravel::Result<HashMap<Uuid, Vec<Self>>> {
        let ids: Vec<Uuid> = parts.iter().map(|p| p.id).collect();
        let items = PackagePartItem::query().filter(PackagePartItem::part_id.is_in(ids));
        let mut by_part: HashMap<Uuid, Vec<PackagePartItem>> = HashMap::new();
        for item in items.order_by(PackagePartItem::id).get().await? {
            by_part.entry(item.part_id).or_default().push(item);
        }
        parts.sort_by_key(|p| (std::cmp::Reverse(p.from_ms), p.part_no));
        let mut sets: HashMap<Uuid, Vec<Self>> = HashMap::new();
        for part in parts {
            let sets = sets.entry(part.package_id).or_default();
            if sets.last().is_none_or(|set| set.from_ms() != part.from_ms) {
                sets.push(Self { parts: Vec::new() });
            }
            let items = by_part.remove(&part.id).unwrap_or_default();
            let set = sets.last_mut().expect("just added");
            set.parts.push(SetPart { part, items });
        }
        Ok(sets)
    }
}

/// `A`, `A or B`, `A, B or C`.
pub fn listed(words: &[&str], last: &str) -> String {
    match words {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [first @ .., end] => format!("{} {last} {end}", first.join(", ")),
    }
}
