//! An item with variants, saved as a whole (025 US1, US4): what the variants share, its options, and
//! which combinations are on at which price. `steps` says what happens to each row; `saving` does it.

mod names;
mod not_for;
mod options;
mod options_check;
pub mod retire;
mod saving;
mod sharing;
mod steps;
mod told;
mod uses;
pub mod wanted;

use laravel::str::Uuid;

use self::saving::Save;
use self::steps::Present;
use self::wanted::Wanted;
use super::add_on_sets::refused;
use super::catalogue_items::{ItemChanges, NewItem, changing, still_listed};
use super::item_asks::AskedChanges;
use super::item_packs::WantedPack;
use super::item_uses::WantedUse;
use super::item_ways::WayChanges;
use crate::models::{CatalogueItem, Families, Family, ItemKind, ItemPrice, ItemWays, SoldAs};
use crate::services::item_usage::ItemUsage;
use crate::support::{Money, on_heap, transaction};

/// Another save came before the page that this one is from.
pub(super) const CHANGED: &str = "This item was changed meanwhile. Open it again.";

/// What every variant of an item has alike (research R3); `None` keeps the stored value.
#[derive(Clone, Debug, Default)]
pub struct Shared {
    pub name: Option<String>,
    pub unit: Option<String>,
    pub pack: Option<Option<WantedPack>>,
    pub icon: Option<String>,
    pub colour: Option<i64>,
    pub asked: AskedChanges,
    pub way: WayChanges,
    pub add_ons: Option<Vec<Uuid>>,
    /// The products; how much of each is each variant's own (027).
    pub uses: Option<Vec<WantedUse>>,
}

/// What an owner changes on an item with variants, or on one that gets them.
#[derive(Default)]
pub struct FamilyChanges {
    pub shared: Shared,
    /// Retires the whole item, or puts it back.
    pub active: Option<bool>,
    /// `None` keeps the variants; `Some(None)` turns them off.
    pub variants: Option<Option<Wanted>>,
    /// Of an item whose variants are turned off, or that has none.
    pub price: Option<Money>,
    pub low_stock: Option<Option<i64>>,
}

/// Adds an item with its variants, and gives its name.
pub async fn create(
    actor: Uuid,
    shop: Uuid,
    kind: ItemKind,
    shared: Shared,
    wanted: Wanted,
    now_ms: i64,
) -> laravel::Result<()> {
    refuse_kind(kind)?;
    transaction::write(async || {
        let sold = shared.way.sold != Some(SoldAs::NotSold);
        let steps = steps::steps(None, &[], &wanted, sold)?;
        let save = Save {
            actor,
            shop,
            kind,
            now_ms,
            shared: &shared,
            retired: false,
        };
        on_heap(|| save.all(None, &[], &wanted, &steps)).await
    })
    .await
}

/// Changes the item that `item` is a variant of, or an item without variants.
pub async fn update(
    actor: Uuid,
    item: &CatalogueItem,
    changes: FamilyChanges,
    now_ms: i64,
) -> laravel::Result<()> {
    transaction::write(async || {
        let item = &still_listed(item).await?;
        let families = Families::of(item.shop_id).await?;
        let family = families.family(item);
        if family.is_none() && !matches!(changes.variants, Some(Some(_))) {
            return on_heap(|| change_plain(actor, item, &changes, now_ms)).await;
        }
        refuse_kind(item.kind)?;
        let rows = rows(item, family.is_some(), &families).await?;
        let present = present(&rows, &families).await?;
        let sold = sold_after(&rows, changes.shared.way).await?;
        let retired_now = rows.iter().all(|(row, _)| !row.active);
        let save = Save {
            actor,
            shop: item.shop_id,
            kind: item.kind,
            now_ms,
            shared: &changes.shared,
            retired: changes.active.map_or(retired_now, |active| !active),
        };
        match (&changes.variants, family) {
            (Some(Some(wanted)), _) => {
                let steps = steps::steps(family, &present, wanted, sold)?;
                on_heap(|| save.all(family, &rows, wanted, &steps)).await
            }
            (Some(None), Some(family)) => {
                let steps = steps::without_variants(&present)?;
                let own = (changes.price, changes.low_stock);
                on_heap(|| save.ended(family, &rows, &steps, own)).await
            }
            (_, family) => {
                let family = family.expect("an item without variants is changed above");
                let wanted = Wanted::as_now(family, &families, &rows);
                let steps = steps::steps(Some(family), &present, &wanted, sold)?;
                on_heap(|| save.all(Some(family), &rows, &wanted, &steps)).await
            }
        }
    })
    .await
}

/// An item without variants that gets none is changed as before them.
async fn change_plain(
    actor: Uuid,
    item: &CatalogueItem,
    changes: &FamilyChanges,
    now_ms: i64,
) -> laravel::Result<()> {
    let own = ItemChanges {
        active: changes.active,
        price: changes.price,
        low_stock: changes.low_stock,
        add_ons: changes.shared.add_ons.clone(),
        uses: changes.shared.uses.clone(),
        ..changes.shared.changes(changes.shared.name.clone())
    };
    changing::check(item, &own)?;
    if let Some(name) = &own.name {
        super::catalogue_items::refuse_taken_name(item.shop_id, name, Some(item.id)).await?;
    }
    changing::change(actor, item, &own, now_ms).await
}

/// Whether the item is sold after a change of its `way`, and so has prices (027).
async fn sold_after(rows: &[Row], way: WayChanges) -> laravel::Result<bool> {
    let Some((first, _)) = rows.first() else {
        return Ok(true);
    };
    let now = ItemWays::of([first.id]).await?.now(first).sold;
    Ok(way.sold.unwrap_or(now) != SoldAs::NotSold)
}

/// A variant and its price, which one that is Not sold does not have.
type Row = (CatalogueItem, Option<ItemPrice>);

/// The variants in the order of the owner, or the one row of an item without them.
async fn rows(item: &CatalogueItem, of: bool, families: &Families) -> laravel::Result<Vec<Row>> {
    let rows = CatalogueItem::query().filter(CatalogueItem::listed(item.shop_id));
    let rows = if of {
        rows.filter(CatalogueItem::family_id.eq(item.family_id))
    } else {
        rows.filter(CatalogueItem::id.eq(item.id))
    };
    let mut items = rows.get().await?;
    items.sort_by_cached_key(|item| families.place(item));
    let ways = ItemWays::of(items.iter().map(|item| item.id)).await?;
    let mut rows = Vec::new();
    for item in items {
        let price = item.current_price().await?;
        let price = price.filter(|_| ways.now(&item).is_sold());
        rows.push((item, price));
    }
    Ok(rows)
}

async fn present(rows: &[Row], families: &Families) -> laravel::Result<Vec<Present>> {
    let Some((first, _)) = rows.first() else {
        return Ok(Vec::new());
    };
    let usage = ItemUsage::of(first.shop_id).await?;
    let present = rows.iter().map(|(item, _)| {
        let label = families.variant(item).map(|variant| variant.label());
        Present {
            item: item.id,
            label: label.unwrap_or_else(|| item.name.clone()),
            values: families.values(item.id).to_vec(),
            was_sold: usage.was_sold(item.id),
            has_places: usage.has_places(item.id),
            used: usage.users(item),
        }
    });
    Ok(present.collect())
}

fn refuse_kind(kind: ItemKind) -> laravel::Result<()> {
    match kind {
        ItemKind::Product | ItemKind::Service => Ok(()),
        _ => Err(refused(
            "variants",
            "Only a product or a service has variants.",
        )),
    }
}

impl Shared {
    /// Without the add-ons, which come with the values that each is not for, and without what is used,
    /// of which each variant has its own amount.
    fn changes(&self, name: Option<String>) -> ItemChanges {
        ItemChanges {
            name,
            unit: self.unit.clone(),
            pack: self.pack.clone(),
            icon: self.icon.clone(),
            colour: self.colour,
            asked: self.asked,
            way: self.way,
            ..ItemChanges::default()
        }
    }

    /// A new variant with what is shared, at `price`.
    fn new_item(&self, kind: ItemKind, name: String, price: Option<Money>) -> NewItem {
        NewItem {
            name,
            kind,
            price,
            unit: self.unit.clone(),
            opening: None,
            low_stock: None,
            pack: self.pack.clone().flatten(),
            icon: self.icon.clone(),
            colour: self.colour,
            asked: self.asked,
            way: self.way,
            add_ons: None,
            uses: None,
            parts: None,
            left_out: None,
        }
    }
}

/// What the option rows of a saved item are: the id of each option with those of its values.
type Stored = Vec<(Uuid, Vec<Uuid>)>;

fn name_of(family: &str, wanted: &Wanted, values: &[usize]) -> String {
    Family::full_name(family, names_of(wanted, values))
}

fn names_of<'a>(wanted: &'a Wanted, values: &'a [usize]) -> impl Iterator<Item = &'a str> {
    let with = wanted.options.iter().zip(values);
    with.map(|(option, value)| option.values[*value].name.trim())
}
