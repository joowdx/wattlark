//! The names of one save: that of the item, those of its variants, and that no other item has one.

use laravel::model::update;

use super::Row;
use super::saving::{Save, of_step};
use super::steps::Steps;
use crate::actions::add_on_sets::refused;
use crate::models::{CatalogueItem, Family, ItemFamily};

impl Save<'_> {
    /// The name of the item without that of a variant.
    pub(super) fn name(&self, family: Option<&Family>, rows: &[Row]) -> String {
        let sent = self.shared.name.as_deref().map(str::trim);
        let stored = family.map(|family| family.item.name.as_str());
        let row = rows.first().map(|(item, _)| item.name.as_str());
        sent.or(stored).or(row).unwrap_or_default().to_owned()
    }

    pub(super) async fn refuse_taken(
        &self,
        family: Option<&Family>,
        own: &[Row],
        name: &str,
        names: &[String],
    ) -> laravel::Result<()> {
        let twice = |(at, name): (usize, &String)| names[..at].contains(name);
        if let Some(at) = names.iter().enumerate().position(twice) {
            let message = format!("Two variants would have the name {}.", names[at]);
            return Err(refused("variants.variants", message));
        }
        let wanted = || std::iter::once(name).chain(names.iter().map(String::as_str));
        let items = CatalogueItem::query()
            .filter(CatalogueItem::listed(self.shop))
            .filter(CatalogueItem::name.is_in(wanted().map(str::to_owned)));
        let items = items.get().await?.into_iter();
        let items = items.filter(|item| own.iter().all(|(row, _)| row.id != item.id));
        let families = ItemFamily::query()
            .filter(ItemFamily::shop_id.eq(self.shop))
            .filter(ItemFamily::ended_ms.is_null())
            .filter(ItemFamily::name.is_in(wanted().map(str::to_owned)));
        let families = families.get().await?.into_iter();
        let families = families.filter(|other| Some(other.id) != family.map(|f| f.item.id));
        let taken: Vec<String> = items
            .map(|item| item.name)
            .chain(families.map(|f| f.name))
            .collect();
        let Some(taken) = wanted().find(|name| taken.iter().any(|taken| taken == name)) else {
            return Ok(());
        };
        let message = format!("There is an item with the name {taken} already.");
        Err(refused("name", message))
    }

    /// Names change places in one save, so a row that gets another one has its id until then.
    pub(super) async fn free_names(
        &self,
        rows: &[Row],
        steps: &Steps,
        names: &[String],
    ) -> laravel::Result<()> {
        for (step, name) in steps.rows.iter().zip(names) {
            if let Some((item, _)) = of_step(rows, step).filter(|(item, _)| item.name != *name) {
                update!(CatalogueItem::query().filter(CatalogueItem::id.eq(item.id)) {
                    name: item.id.to_string(),
                })
                .await?;
            }
        }
        Ok(())
    }
}
