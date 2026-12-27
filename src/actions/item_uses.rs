//! What an item uses each time it is sold (027 US1): the rules of the list, and a new set when it
//! changes. A set is never edited, so that a sale takes what the item used then.

use std::collections::{HashMap, HashSet};

use laravel::model::create;
use laravel::str::Uuid;
use laravel::validation::InvalidInput;
use serde_json::{Value, json};

use super::add_on_sets::refused;
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, CatalogueItem, ItemFamily, ItemKind, NewAuditEntry, Use,
    UseSet, UseSetItem, Uses,
};
use crate::services::sales_ledger;

const MOST: i64 = 100_000;

/// One product as the owner filled it in.
#[derive(Clone, Debug)]
pub struct WantedUse {
    /// None while nothing is picked.
    pub product: Option<Uuid>,
    pub amount: WantedAmount,
}

/// What cannot be read as a whole number is sent out of range.
#[derive(Clone, Debug)]
pub enum WantedAmount {
    /// Of an item without variants, or alike for all of them.
    Same(Option<i64>),
    /// One for each variant, in the order that the variants were sent. None or 0 is nothing.
    Each(Vec<Option<i64>>),
}

impl WantedUse {
    fn of(&self, variant: Option<usize>) -> Option<Use> {
        let amount = match &self.amount {
            WantedAmount::Same(amount) => *amount,
            WantedAmount::Each(amounts) => variant.and_then(|at| *amounts.get(at)?),
        };
        Some(Use {
            product: self.product?,
            amount: amount.filter(|amount| *amount > 0)?,
            paused: false,
        })
    }
}

/// What the variant that was sent at place `variant` uses; None for an item without variants.
pub(super) fn of(wanted: &[WantedUse], variant: Option<usize>) -> Vec<Use> {
    wanted.iter().filter_map(|used| used.of(variant)).collect()
}

/// Refuses what an item of `kind` cannot use, all at once. `variants` are the places of the variants
/// that there are after the save.
pub(super) async fn check(
    shop: Uuid,
    kind: ItemKind,
    wanted: &[WantedUse],
    variants: &[usize],
) -> laravel::Result<()> {
    if wanted.is_empty() {
        return Ok(());
    }
    if !kind.uses_products() {
        let message = "Only a wash, a dry or a service uses products.";
        return Err(refused("uses", message));
    }
    let sent = || wanted.iter().filter_map(|used| used.product);
    let items = named(shop, sent()).await?;
    let families = ItemFamily::query()
        .filter(ItemFamily::shop_id.eq(shop))
        .filter(ItemFamily::ended_ms.is_null())
        .filter(ItemFamily::id.is_in(sent()));
    let families: HashSet<Uuid> = families.get().await?.into_iter().map(|f| f.id).collect();

    let mut errors = InvalidInput::new();
    let mut seen = HashSet::new();
    for (i, used) in wanted.iter().enumerate() {
        let item = used.product.and_then(|product| items.get(&product));
        let right = item.is_some_and(|item| item.active && item.kind.stocked());
        if used.product.is_some_and(|id| families.contains(&id)) {
            errors.add(format!("uses.{i}.item_id"), "Pick which one.");
        } else if !right || !seen.insert(used.product) {
            let message = "Pick a product that is in the price list, once.";
            errors.add(format!("uses.{i}.item_id"), message);
        }
        check_amount(&format!("uses.{i}"), &used.amount, variants, &mut errors);
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.into())
    }
}

fn check_amount(at: &str, amount: &WantedAmount, variants: &[usize], errors: &mut InvalidInput) {
    let whole = "Type a whole number from 1 to 100,000.";
    match amount {
        WantedAmount::Same(amount) => {
            if !amount.is_some_and(|amount| (1..=MOST).contains(&amount)) {
                errors.add(format!("{at}.amount"), whole);
            }
        }
        WantedAmount::Each(amounts) => {
            let amounts: Vec<i64> = amounts.iter().map(|a| a.unwrap_or(0)).collect();
            for (place, amount) in amounts.iter().enumerate() {
                if !(0..=MOST).contains(amount) {
                    errors.add(format!("{at}.amounts.{place}"), whole);
                }
            }
            let uses = |place: &usize| amounts.get(*place).is_some_and(|amount| *amount != 0);
            if !variants.iter().any(uses) {
                let message = "At least one variant must use it. Remove it instead.";
                errors.add(format!("{at}.amounts"), message);
            }
        }
    }
}

/// Checks and stores what `item`, which has no variants, uses from now on. Runs in the transaction
/// that saves the item, as all that stores a set here.
pub(super) async fn set(
    actor: Uuid,
    item: &CatalogueItem,
    wanted: &[WantedUse],
    now_ms: i64,
) -> laravel::Result<()> {
    check(item.shop_id, item.kind, wanted, &[]).await?;
    save(actor, item, Some(of(wanted, None)), item.id, now_ms).await
}

/// Stores `sent` as what `item` uses from now on, unless it uses that already. What `like` has paused
/// goes along, as the form does not show it; without anything sent, `item` uses what `like` does.
pub(super) async fn save(
    actor: Uuid,
    item: &CatalogueItem,
    sent: Option<Vec<Use>>,
    like: Uuid,
    now_ms: i64,
) -> laravel::Result<()> {
    let present = Uses::present([item.id, like]).await?;
    let stored = present.get(&like).map_or(&[][..], |uses| &uses.items);
    let next = match sent {
        None => stored.to_vec(),
        Some(mut next) => {
            next.extend(stored.iter().filter(|used| used.paused));
            next
        }
    };
    write(actor, item, present.get(&item.id), next, now_ms).await
}

/// Leaves `product` out of what each item uses while it is retired, or takes it up again.
pub(super) async fn pause(
    actor: Uuid,
    product: &CatalogueItem,
    paused: bool,
    now_ms: i64,
) -> laravel::Result<()> {
    let using = Uses::with(product.shop_id, product.id).await?;
    let items = named(product.shop_id, using.iter().map(|uses| uses.set.item_id)).await?;
    for uses in &using {
        let Some(item) = items.get(&uses.set.item_id) else {
            continue;
        };
        let mut next = uses.items.clone();
        for used in next.iter_mut().filter(|used| used.product == product.id) {
            used.paused = paused;
        }
        write(actor, item, Some(uses), next, now_ms).await?;
    }
    Ok(())
}

/// Takes `gone` out of what every item uses, also where it is paused.
pub(super) async fn remove(
    actor: Uuid,
    shop: Uuid,
    gone: &[Uuid],
    now_ms: i64,
) -> laravel::Result<()> {
    let items = CatalogueItem::query()
        .filter(CatalogueItem::listed(shop))
        .order_by(CatalogueItem::name);
    let items = items.get().await?;
    let present = Uses::present(items.iter().map(|item| item.id)).await?;
    for item in &items {
        let Some(uses) = present.get(&item.id) else {
            continue;
        };
        let mut next = uses.items.clone();
        next.retain(|used| !gone.contains(&used.product));
        write(actor, item, Some(uses), next, now_ms).await?;
    }
    Ok(())
}

async fn write(
    actor: Uuid,
    item: &CatalogueItem,
    before: Option<&Uses>,
    next: Vec<Use>,
    now_ms: i64,
) -> laravel::Result<()> {
    let stored = before.map_or(&[][..], |uses| &uses.items);
    if same(stored, &next) {
        return Ok(());
    }
    // Two changes in one millisecond are two sets.
    let from_ms = before.map_or(now_ms, |uses| now_ms.max(uses.set.from_ms + 1));
    let set = create!(UseSet {
        shop_id: item.shop_id,
        item_id: item.id,
        from_ms,
        set_by: actor,
    })
    .await?;
    for (place, used) in (1..).zip(&next) {
        create!(UseSetItem {
            set_id: set.id,
            product_id: used.product,
            shop_id: item.shop_id,
            amount: used.amount,
            place,
            paused: used.paused,
        })
        .await?;
    }
    tell(actor, item, stored, &Uses { set, items: next }).await
}

/// Where a paused one stands says nothing.
fn same(stored: &[Use], next: &[Use]) -> bool {
    [true, false].into_iter().all(|paused| {
        let of = |used: &&Use| used.paused == paused;
        stored.iter().filter(of).eq(next.iter().filter(of))
    })
}

/// The change in the history: the new set, and the names of what is used and was before.
async fn tell(
    actor: Uuid,
    item: &CatalogueItem,
    before: &[Use],
    next: &Uses,
) -> laravel::Result<()> {
    let products = before.iter().chain(&next.items).map(|used| used.product);
    let products = named(item.shop_id, products).await?;
    let told = |uses: &[Use]| -> Value {
        let one = |used: &Use| {
            let product = products.get(&used.product);
            json!({
                "id": used.product,
                "name": product.map(|product| &product.name),
                "unit": product.map(|product| &product.unit),
                "amount": used.amount,
                "paused": used.paused,
            })
        };
        uses.iter().map(one).collect()
    };
    let mut data = sales_ledger::use_set_data(next);
    data["uses"] = json!({ "from": told(before), "to": told(&next.items) });
    AuditEntry::append(NewAuditEntry {
        actor: Some(actor),
        shop: Some(item.shop_id),
        entity: AuditEntity::Item,
        entity_id: item.id,
        action: AuditAction::Update,
        data,
    })
    .await?;
    Ok(())
}

async fn named(
    shop: Uuid,
    ids: impl IntoIterator<Item = Uuid>,
) -> laravel::Result<HashMap<Uuid, CatalogueItem>> {
    let items = CatalogueItem::query()
        .filter(CatalogueItem::listed(shop))
        .filter(CatalogueItem::id.is_in(ids));
    Ok(items.get().await?.into_iter().map(|i| (i.id, i)).collect())
}
