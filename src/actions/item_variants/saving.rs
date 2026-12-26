//! Does the steps of one save, in the transaction of the caller: rows that go, rows that get other
//! values or names, and new ones, each with its own entry in the change history.

use laravel::model::{create, update};
use laravel::str::Uuid;
use serde_json::{Value, json};

use super::steps::{Step, Steps};
use super::wanted::Wanted;
use super::{Row, Shared, Stored, name_of, names_of, options, told};
use crate::actions::catalogue_items::adding::{self, VariantOf};
use crate::actions::catalogue_items::{ItemChanges, changing};
use crate::actions::{add_on_sets, package_parts};
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, CatalogueItem, Family, ItemFamily, ItemKind,
    NewAuditEntry, NotFor,
};
use crate::support::Money;

pub(super) struct Save<'a> {
    pub actor: Uuid,
    pub shop: Uuid,
    pub kind: ItemKind,
    pub now_ms: i64,
    /// What the owner sent.
    pub shared: &'a Shared,
    /// Whether the whole item is retired after this.
    pub retired: bool,
}

impl Save<'_> {
    pub async fn all(
        &self,
        family: Option<&Family>,
        rows: &[Row],
        wanted: &Wanted,
        steps: &Steps,
    ) -> laravel::Result<()> {
        let name = self.name(family, rows);
        let names = steps.rows.iter().map(|s| name_of(&name, wanted, &s.values));
        let names: Vec<String> = names.collect();
        self.refuse_taken(family, rows, &name, &names).await?;
        self.check_uses(steps).await?;
        self.drop_rows(rows, &steps.dropped).await?;
        self.free_names(rows, steps, &names).await?;

        let id = self.save_family(family, &name).await?;
        let stored = options::save(self.shop, id, family, wanted, self.now_ms).await?;
        let not_for = self.not_for(rows, wanted, steps, &stored).await?;
        let mut source = None;
        for (step, name) in steps.rows.iter().zip(&names) {
            if let Some((item, _)) = of_step(rows, step) {
                self.keep(item, id, step, name, wanted, &stored).await?;
                self.offer(item, not_for.as_ref()).await?;
                self.uses(item, step, item.id).await?;
                source = source.or(Some(item.id));
            }
        }
        let shared = self.shared_by_all(rows).await?;
        // What is offered was just saved on a present row, retired add-ons too.
        let same_as = source.or(rows.first().map(|(item, _)| item.id));
        for (step, name) in steps.rows.iter().zip(&names) {
            if step.item.is_none() {
                let of = variant_of(id, step, wanted, &stored);
                let item = self.add(&shared, step, name, &of).await?;
                if let Some(same_as) = same_as {
                    add_on_sets::copy(self.actor, &item, same_as, self.now_ms).await?;
                }
                if source.is_none() {
                    self.offer(&item, not_for.as_ref()).await?;
                }
                let like = same_as.unwrap_or(item.id);
                self.uses(&item, step, like).await?;
            }
        }

        let before = family.map(told::stored);
        let after = told::saved(&name, wanted, &stored);
        let became = steps.rows.iter().find(|step| step.item.is_some());
        let named = wanted.options.iter().any(|option| option.id.is_none());
        let became = became.filter(|_| named).map(|step| {
            let new = wanted.options.iter().zip(names_of(wanted, &step.values));
            let new = new.filter(|(option, _)| option.id.is_none());
            new.map(|(_, name)| name).collect::<Vec<_>>().join(", ")
        });
        self.tell_family(id, before, Some(after), became).await
    }

    /// Turns the variants off: one row is the item again, and the others go.
    pub async fn ended(
        &self,
        family: &Family,
        rows: &[Row],
        steps: &Steps,
        (price, low_stock): (Option<Money>, Option<Option<i64>>),
    ) -> laravel::Result<()> {
        let name = self.name(Some(family), rows);
        self.refuse_taken(Some(family), rows, &name, &[]).await?;
        self.drop_rows(rows, &steps.dropped).await?;
        update!(ItemFamily::query().filter(ItemFamily::id.eq(family.item.id)) {
            ended_ms: Some(self.now_ms),
        })
        .await?;
        for (item, _) in steps.rows.iter().filter_map(|step| of_step(rows, step)) {
            self.put_in(item, None).await?;
            let changes = ItemChanges {
                active: Some(!self.retired),
                price,
                low_stock,
                add_ons: self.shared.add_ons.clone(),
                uses: self.shared.uses.clone(),
                ..self.shared.changes(Some(name.clone()))
            };
            changing::check(item, &changes)?;
            changing::change(self.actor, item, &changes, self.now_ms).await?;
        }
        let before = Some(told::stored(family));
        self.tell_family(family.item.id, before, None, None).await
    }

    async fn save_family(&self, family: Option<&Family>, name: &str) -> laravel::Result<Uuid> {
        let Some(family) = family else {
            let new = create!(ItemFamily {
                shop_id: self.shop,
                name: name,
                kind: self.kind,
            });
            return Ok(new.await?.id);
        };
        let id = family.item.id;
        update!(ItemFamily::query().filter(ItemFamily::id.eq(id)) { name: name.to_owned() })
            .await?;
        Ok(id)
    }

    /// A row that was never sold makes way. It stays in the store, in no list.
    async fn drop_rows(&self, rows: &[Row], dropped: &[Uuid]) -> laravel::Result<()> {
        for (item, _) in rows.iter().filter(|(item, _)| dropped.contains(&item.id)) {
            package_parts::check_active(item, false).await?;
            update!(CatalogueItem::query().filter(CatalogueItem::id.eq(item.id)) {
                active: false,
                retired_with_item: false,
                dropped_ms: Some(self.now_ms),
            })
            .await?;
            self.tell(item.id, json!({ "dropped": true })).await?;
        }
        Ok(())
    }

    async fn keep(
        &self,
        item: &CatalogueItem,
        family: Uuid,
        step: &Step,
        name: &str,
        wanted: &Wanted,
        stored: &Stored,
    ) -> laravel::Result<()> {
        self.put_in(item, Some(family)).await?;
        let values = variant_of(family, step, wanted, stored).values.into_iter();
        let new = values.zip(&wanted.options);
        let new = new.filter(|(_, option)| option.id.is_none());
        let new: Vec<(Uuid, Uuid)> = new.map(|(value, _)| value).collect();
        adding::give_values(item, &new).await?;

        let own = step.wanted.as_ref();
        let changes = ItemChanges {
            active: Some(step.on && !self.retired),
            price: own.and_then(|own| own.price_minor).map(Money),
            low_stock: own.map(|own| own.low_stock),
            ..self.shared.changes(Some(name.to_owned()))
        };
        changing::check(item, &changes)?;
        changing::change(self.actor, item, &changes, self.now_ms).await?;
        self.mark(item, step.on).await
    }

    async fn add(
        &self,
        shared: &Shared,
        step: &Step,
        name: &str,
        of: &VariantOf,
    ) -> laravel::Result<CatalogueItem> {
        let own = step.wanted.as_ref().expect("a new row is one that is on");
        let price = Money(own.price_minor.unwrap_or_default());
        let mut new = shared.new_item(self.kind, name.to_owned(), price);
        new.opening = own.opening;
        new.low_stock = own.low_stock;
        adding::check(&new)?;
        let item = adding::add(self.actor, self.shop, &new, Some(of), self.now_ms).await?;
        if self.retired {
            let changes = ItemChanges {
                active: Some(false),
                ..ItemChanges::default()
            };
            changing::change(self.actor, &item, &changes, self.now_ms).await?;
        }
        self.mark(&item, step.on).await?;
        Ok(item)
    }

    /// The add-ons that were sent, with the values that each is not for.
    async fn offer(&self, item: &CatalogueItem, not_for: Option<&NotFor>) -> laravel::Result<()> {
        let add_ons = self.shared.add_ons.as_deref();
        add_on_sets::save_not_for(self.actor, item, add_ons, not_for, self.now_ms).await
    }

    /// Makes `item` a variant of `family`, or of none, without the mark of a retired item, which an
    /// item on sale cannot have.
    async fn put_in(&self, item: &CatalogueItem, family: Option<Uuid>) -> laravel::Result<()> {
        if item.family_id != family || item.retired_with_item {
            update!(CatalogueItem::query().filter(CatalogueItem::id.eq(item.id)) {
                family_id: family,
                retired_with_item: false,
            })
            .await?;
        }
        Ok(())
    }

    /// A variant that is on, of an item that is retired, comes back with it.
    async fn mark(&self, item: &CatalogueItem, on: bool) -> laravel::Result<()> {
        if self.retired && on {
            update!(CatalogueItem::query().filter(CatalogueItem::id.eq(item.id)) {
                retired_with_item: true,
            })
            .await?;
        }
        Ok(())
    }

    async fn tell_family(
        &self,
        family: Uuid,
        from: Option<Value>,
        to: Option<Value>,
        became: Option<String>,
    ) -> laravel::Result<()> {
        if from == to {
            return Ok(());
        }
        let mut data = json!({ "family": { "from": from, "to": to } });
        if let Some(became) = became {
            data["present"] = json!(became);
        }
        self.tell(family, data).await
    }

    async fn tell(&self, entity_id: Uuid, data: Value) -> laravel::Result<()> {
        AuditEntry::append(NewAuditEntry {
            actor: Some(self.actor),
            shop: Some(self.shop),
            entity: AuditEntity::Item,
            entity_id,
            action: AuditAction::Update,
            data,
        })
        .await?;
        Ok(())
    }
}

pub(super) fn of_step<'a>(rows: &'a [Row], step: &Step) -> Option<&'a Row> {
    rows.iter().find(|(item, _)| Some(item.id) == step.item)
}

fn variant_of(family: Uuid, step: &Step, wanted: &Wanted, stored: &Stored) -> VariantOf {
    let values = stored.iter().zip(&step.values);
    VariantOf {
        family,
        values: values.map(|((id, of), at)| (*id, of[*at])).collect(),
        names: names_of(wanted, &step.values).map(str::to_owned).collect(),
    }
}
