//! A held sale that adds to an order (024 US8), as the owner reads it: the order, and what was taken
//! with which of its single items.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::held_contents::{HeldContent, Read, items, name};
use super::held_misfits::{wrong_offer, wrong_price};
use super::held_orders::{find, known};
use super::held_records::money;
use super::held_sales::{HeldAddOn, Paid, paid, total};
use crate::actions::order_additions::NewAddition;
use crate::actions::phone_records::Reference;
use crate::models::{HeldReason, PhoneRecord, SaleLine, Shop};

#[derive(Debug, Serialize)]
pub struct HeldAddition {
    /// The item that it was taken with. None while the order's own sale is held.
    pub with: Option<String>,
    #[serde(flatten)]
    pub add_on: HeldAddOn,
}

pub(super) async fn read(
    shop: &Shop,
    record: &PhoneRecord,
    order: &Reference,
    new: NewAddition,
) -> laravel::Result<Read> {
    let order = find(record, order).await?;
    let sale = order.iter().map(|order| order.sale_id);
    let lines = SaleLine::query().filter(SaleLine::sale_id.is_in(sale));
    let lines = lines.get().await?.into_iter();
    let with: HashMap<i64, Uuid> = lines.map(|line| (line.line_no, line.item_id)).collect();
    let sold = new.add_ons.iter().map(|added| added.add_on.item_id);
    let items = items(shop, sold.chain(with.values().copied()).collect()).await?;
    let sent = || new.add_ons.iter().map(|added| &added.add_on);
    let (reason, before) = (record.held_reason, record.made_ms);
    let wrong_price = match reason {
        Some(HeldReason::UnknownPrice) => {
            let shown = sent().map(|a| (a.item_id, a.shown_minor)).collect();
            wrong_price(shop, &items, shown, before).await?
        }
        _ => None,
    };
    let wrong_parts = match reason {
        Some(HeldReason::UnknownParts) => {
            let added = new.add_ons.iter();
            let added = added.filter_map(|a| Some((*with.get(&a.line_no)?, a.add_on.clone())));
            wrong_offer(shop.id, &items, &added.collect::<Vec<_>>(), before).await?
        }
        _ => None,
    };
    let total = total(sent().map(|a| (a.shown_minor, a.quantity)));
    let add_ons = new.add_ons.iter().map(|added| HeldAddition {
        with: with.get(&added.line_no).map(|item| name(&items, *item)),
        add_on: HeldAddOn::new(shop, &items, &added.add_on),
    });
    let add_ons = add_ons.collect();
    let Paid {
        stored,
        payment,
        clash,
    } = paid(shop, record, new.payment, total).await?;
    Ok(Read {
        content: Some(HeldContent::Sale {
            payment,
            name: None,
            name_missing: false,
            sale_id: stored.map(|sale| sale.id),
            order_number: None,
            total: money(total, shop),
            lines: Vec::new(),
            adds_to: known(order).await?,
            add_ons,
        }),
        clash,
        wrong_price,
        wrong_parts,
    })
}
