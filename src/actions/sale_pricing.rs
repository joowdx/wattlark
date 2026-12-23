//! What a sale's lines cost: each at the price the seller saw (003 research R7), each machine
//! service on one active machine of its kind.

use laravel::str::Uuid;
use laravel::validation::InvalidInput;

use super::sales::NewLine;
use crate::models::{CatalogueItem, Machine, MachineKind, Shop};
use crate::support::Money;

/// A line that passed every check, ready to store.
pub struct Priced {
    pub item: CatalogueItem,
    pub machine_id: Option<Uuid>,
    pub quantity: i64,
    pub unit: Money,
    pub total: Money,
}

/// Checks every line against the price list and the machines, collecting one error per line.
pub async fn price_lines(shop: &Shop, lines: &[NewLine]) -> laravel::Result<Vec<Priced>> {
    let mut errors = InvalidInput::new();
    let mut price_changed = false;
    let mut priced = Vec::with_capacity(lines.len());
    for (i, line) in lines.iter().enumerate() {
        let item_field = format!("lines.{i}.item_id");
        let item = CatalogueItem::find(line.item_id)
            .await?
            .filter(|item| item.shop_id == shop.id);
        let Some(item) = item else {
            errors.add(item_field, "Pick an item from the price list.");
            continue;
        };
        if !item.active {
            errors.add(item_field, format!("{} is no longer sold.", item.name));
            continue;
        }
        let Some(price) = item.current_price().await? else {
            errors.add(item_field, format!("{} has no price.", item.name));
            continue;
        };
        let unit = Money(price.price_minor);
        if unit.0 != line.shown_minor {
            let shown = Money(line.shown_minor).format(&shop.currency);
            let now = unit.format(&shop.currency);
            errors.add(item_field, format!("Price changed from {shown} to {now}."));
            price_changed = true;
        }
        if let Err(message) = check_machine(shop, &item, line.machine_id).await? {
            errors.add(format!("lines.{i}.machine_id"), message);
        }
        let Some(total) = unit.checked_mul(line.quantity) else {
            errors.add(format!("lines.{i}.quantity"), "This quantity is too large.");
            continue;
        };
        priced.push(Priced {
            machine_id: line.machine_id,
            quantity: line.quantity,
            unit,
            total,
            item,
        });
    }
    if errors.is_empty() {
        return Ok(priced);
    }
    if price_changed {
        errors.add("_code", "price_changed");
    }
    Err(errors.into())
}

/// `Ok(Err(message))` when the line's machine does not fit its item.
async fn check_machine(
    shop: &Shop,
    item: &CatalogueItem,
    machine: Option<Uuid>,
) -> laravel::Result<Result<(), String>> {
    let Some(kind) = item.kind.machine() else {
        return Ok(match machine {
            None => Ok(()),
            Some(_) => Err(format!("{} is not a machine service.", item.name)),
        });
    };
    let name = match kind {
        MachineKind::Washer => "washer",
        MachineKind::Dryer => "dryer",
    };
    let Some(id) = machine else {
        return Ok(Err(format!("Pick the {name} for {}.", item.name)));
    };
    let fits = Machine::find(id)
        .await?
        .is_some_and(|m| m.shop_id == shop.id && m.active && m.kind == kind);
    Ok(if fits {
        Ok(())
    } else {
        Err(format!("Pick an active {name} of this shop."))
    })
}
