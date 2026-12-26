//! A row of Item totals: an item, a package with what was in it, or an item with its variants (003
//! AS4-5, 018 FR-023, 025 research R12).

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::MoneyResource;
use crate::models::{Families, ItemKind, ItemTotal};
use crate::support::Money;

#[derive(Debug, Serialize)]
pub struct ItemTotalRow {
    /// Of an item with variants, the id of the item itself.
    pub item_id: Uuid,
    pub name: String,
    pub kind: ItemKind,
    pub icon: Option<String>,
    pub colour: Option<i64>,
    pub quantity: i64,
    /// How many of `quantity` were taken with another item (024).
    pub as_add_on: i64,
    pub amount: MoneyResource,
    pub unpaid: MoneyResource,
    /// What was in a package, with the shares of its money; no field for any other item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<ItemTotalRow>>,
    /// What an item with variants sold of each, which is what its own figures add up; no field for any
    /// other item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variants: Option<Vec<ItemTotalRow>>,
}

impl ItemTotalRow {
    /// `totals` with the variants of an item in its one row.
    pub fn list(totals: Vec<ItemTotal>, families: &Families, currency: &str) -> Vec<Self> {
        let mut rows = Vec::new();
        let mut of_family: HashMap<Uuid, Vec<ItemTotal>> = HashMap::new();
        for total in totals {
            match total.family_id {
                Some(family) => of_family.entry(family).or_default().push(total),
                None => rows.push(Self::new(total, currency)),
            }
        }
        for (family, totals) in of_family {
            rows.push(Self::with_variants(family, totals, families, currency));
        }
        rows.sort_by(|a, b| (&a.name, a.item_id).cmp(&(&b.name, b.item_id)));
        rows
    }

    fn new(total: ItemTotal, currency: &str) -> Self {
        let money = |minor| MoneyResource::new(Money(minor), currency);
        let items = total.items.into_iter().map(|t| Self::new(t, currency));
        Self {
            item_id: total.item_id,
            name: total.name,
            kind: total.kind,
            icon: total.icon,
            colour: total.colour,
            quantity: total.quantity,
            as_add_on: total.as_add_on,
            amount: money(total.amount_minor),
            unpaid: money(total.unpaid_minor),
            items: (total.kind == ItemKind::Package).then(|| items.collect()),
            variants: None,
        }
    }

    /// The sum of `totals`, which are all of one item, with a line for each. What was sold before it
    /// had variants comes last (AS6-4).
    fn with_variants(
        family: Uuid,
        mut totals: Vec<ItemTotal>,
        families: &Families,
        currency: &str,
    ) -> Self {
        let place = |total: &ItemTotal| families.places(family, total.item_id);
        totals.sort_by_cached_key(|total| (total.variant.is_none(), place(total)));
        let sum = |of: fn(&ItemTotal) -> i64| totals.iter().map(of).sum::<i64>();
        let money = |minor| MoneyResource::new(Money(minor), currency);
        let first = &totals[0];
        let sold_as = first.variant.as_ref().map(|variant| &variant.name);
        let now = families.get(family).map(|family| &family.item.name);
        Self {
            item_id: family,
            name: now.or(sold_as).unwrap_or(&first.name).clone(),
            kind: first.kind,
            icon: first.icon.clone(),
            colour: first.colour,
            quantity: sum(|t| t.quantity),
            as_add_on: sum(|t| t.as_add_on),
            amount: money(sum(|t| t.amount_minor)),
            unpaid: money(sum(|t| t.unpaid_minor)),
            items: None,
            variants: Some(
                totals
                    .into_iter()
                    .map(|total| {
                        let label = total.variant.as_ref().map(|variant| variant.label());
                        let name = label.unwrap_or_else(|| "Without a variant".to_owned());
                        Self::new(ItemTotal { name, ..total }, currency)
                    })
                    .collect(),
            ),
        }
    }
}
