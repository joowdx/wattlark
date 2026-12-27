//! Adding to an order that is in the queue (024 US8, research R6): a sale of its own without lines, in
//! the shift of whoever makes it, whose add-ons name lines of the order's first sale. That one never
//! changes.

use std::collections::BTreeMap;

use laravel::db;
use laravel::http::StatusCode;
use laravel::model::create;
use laravel::prelude::*;
use laravel::str::Uuid;

use super::places::{Entering, Place};
use super::queue_entries::Submission;
use super::sale_add_ons::{self, MOST, NewAddOn, PricedAddOn, With, only_one};
use super::sale_payments::{self, NewPayment};
use super::sale_photos::Taken;
use super::sale_pricing::Faults;
use super::{Made, Refusal, item_queues, sale_stock, sales};
use crate::models::{
    AdditionReason, AskedFor, Asks, CatalogueItem, Families, ItemWays, Order, OrderAddition, Sale,
    SaleLine, Shop, SoldItem, User,
};
use crate::services::order_states::{self, OrderState};
use crate::services::{queue_news, sales_ledger, stock_ledger};
use crate::support::transaction;

/// Where the add-ons are in what was sent.
const FIELD: &str = "add_ons";

#[derive(Clone)]
pub struct NewAddition {
    pub submit_key: String,
    pub payment: NewPayment,
    pub add_ons: Vec<AddedOn>,
}

#[derive(Clone)]
pub struct AddedOn {
    /// The line of the order's first sale.
    pub line_no: i64,
    pub add_on: NewAddOn,
}

/// A line of the first sale and what is added to it.
struct Added {
    line: SaleLine,
    item: CatalogueItem,
    add_ons: Vec<PricedAddOn>,
}

/// Records the sale that adds to `order`, once per `submit_key`. `phone` is the tablet it came from;
/// None on the web.
pub async fn record(
    actor: &User,
    order: &Order,
    place: Place<'_>,
    new: NewAddition,
    phone: Option<Uuid>,
    made: &Made,
) -> laravel::Result<Sale> {
    if let Some(sale) = sales::known(order.shop_id, &new.submit_key).await? {
        return Ok(sale);
    }
    let by = Submission {
        user: actor.id,
        key: &new.submit_key,
        phone,
        made,
    };
    let stored = transaction::write(async || Box::pin(store(order, place, &new, &by)).await).await;
    match stored {
        // The same key won a race with this request: answer with the stored sale.
        Err(error) if db::is_unique_violation(&error) => {
            let known = sales::known(order.shop_id, &new.submit_key).await?;
            known.ok_or(error)
        }
        other => other,
    }
}

async fn store(
    order: &Order,
    place: Place<'_>,
    new: &NewAddition,
    by: &Submission<'_>,
) -> laravel::Result<Sale> {
    let made = by.made;
    let shift = place.shift_for(Entering::Sale, made).await?;
    let shop = Shop::find(order.shop_id).await?.or_abort(404)?;
    let state = order_states::of(vec![order.clone()]).await?;
    let state = state.into_iter().next().or_abort(404)?;
    let gone = gone(&state, &new.add_ons);
    if let Some(reason) = gone.filter(|_| !made.waited()) {
        return Err(refuse(&state, reason));
    }
    let (lines, added) = checked(&shop, order, &new.add_ons, made).await?;
    let asked = added.iter().flat_map(|a| &a.add_ons).map(|a| a.asked);
    item_queues::check_sold(shop.id, asked, FIELD).await?;
    let ways = ItemWays::of(new.add_ons.iter().map(|a| a.add_on.item_id)).await?;
    let repeated = repeated(&state, &added, &ways, made)?;
    let takes = added
        .iter()
        .flat_map(|a| sale_stock::of_add_ons(FIELD, &a.add_ons));
    sale_stock::check(&shop, &takes.collect::<Vec<_>>(), made).await?;
    let paid = sale_payments::check(&shop, &new.payment, made).await?;
    let amounts = added.iter().flat_map(|a| &a.add_ons).map(|a| a.total);
    let total = sales::total(amounts, FIELD)?;
    let (sale, receipt) = sales::insert(shop.id, shift.map(|s| s.id), paid, total, by).await?;
    // Before its add-ons, which may be with lines of another sale only because of it.
    let addition = create!(OrderAddition {
        sale_id: sale.id,
        shop_id: shop.id,
        order_id: order.id,
        reason: gone.or(repeated.then_some(AdditionReason::Repeated)),
    })
    .await?;
    let mut add_ons = Vec::with_capacity(new.add_ons.len());
    for Added {
        line,
        add_ons: with_it,
        ..
    } in &added
    {
        add_ons.extend(sale_add_ons::save(sale.id, line, with_it).await?);
    }
    let mut data = sales_ledger::addition_data(&sale, order, &addition, &lines, &add_ons);
    let sold = SoldItem::by_sale(lines, Vec::new(), add_ons).remove(&sale.id);
    let stock = sale_stock::leaves(&sale, &sold.unwrap_or_default(), made).await?;
    data["stock"] = stock_ledger::many(&stock);
    sales::tell(&sale, data, receipt, made).await?;
    queue_news::after_save(order).await?;
    Ok(sale)
}

/// Why `add_ons` cannot be added to the order any more: all of it is gone, or one of what they are added to.
fn gone(state: &OrderState, add_ons: &[AddedOn]) -> Option<AdditionReason> {
    if state.voided_ms.is_some() {
        return Some(AdditionReason::Voided);
    }
    let out = |added: &AddedOn| state.is_out(added.line_no, added.add_on.piece);
    let out = state.release().is_some() || add_ons.iter().any(out);
    out.then_some(AdditionReason::Released)
}

fn refuse(state: &OrderState, reason: AdditionReason) -> laravel::Error {
    let (code, message) = match reason {
        AdditionReason::Voided => ("voided", "The sale of this order was voided."),
        _ if state.release().is_none() => ("already_released", "This item was already released."),
        _ => ("released", "This order was already released."),
    };
    Refusal::error(StatusCode::CONFLICT, code, None, message)
}

/// The lines of the first sale, and what is added to some of them as it can be taken now, or could be
/// when the tablet made it.
async fn checked(
    shop: &Shop,
    order: &Order,
    new: &[AddedOn],
    made: &Made,
) -> laravel::Result<(Vec<SaleLine>, Vec<Added>)> {
    let mut faults = Faults::default();
    if new.is_empty() {
        faults.invalid(FIELD, "Add at least one item.");
    }
    if new.len() > MOST {
        faults.invalid(FIELD, format!("A sale can have up to {MOST} add-ons."));
    }
    let lines = SaleLine::query().filter(SaleLine::sale_id.eq(order.sale_id));
    let lines = lines.order_by(SaleLine::line_no).get().await?;
    let mut by_line: BTreeMap<i64, Vec<(usize, &NewAddOn)>> = BTreeMap::new();
    for (at, added) in new.iter().enumerate() {
        let of_line = by_line.entry(added.line_no).or_default();
        of_line.push((at, &added.add_on));
    }
    let families = Families::of(shop.id).await?;
    let mut found = Vec::with_capacity(by_line.len());
    for (line_no, sent) in by_line {
        let Some(line) = lines.iter().find(|line| line.line_no == line_no) else {
            for (at, _) in sent {
                faults.invalid(format!("{FIELD}.{at}.line"), "This is not in the order.");
            }
            continue;
        };
        let item = CatalogueItem::find_or_fail(line.item_id).await?;
        let with = With {
            item: &item,
            families: &families,
            pieces: line.quantity,
            asked: AskedFor {
                photo: line.asks_photo,
                name: Asks::No,
                tracked: line.tracked,
                queue: line.queue_id,
            },
            taken: &Taken::default(),
            field: FIELD.to_owned(),
        };
        let checked = sale_add_ons::check(shop, &with, &sent, made, &mut faults).await?;
        found.push(Added {
            line: line.clone(),
            add_ons: checked.into_iter().flatten().map(unasked).collect(),
            item,
        });
    }
    faults.end()?;
    Ok((lines, found))
}

/// Neither a photo nor a name is asked for: the order has its own by now (AS8-10).
fn unasked(mut add_on: PricedAddOn) -> PricedAddOn {
    add_on.asked.photo = Asks::No;
    add_on.asked.name = Asks::No;
    add_on.no_photo = None;
    add_on
}

/// Whether a single item has already one of what is `added` and One only. Refused when somebody waits
/// for the answer.
fn repeated(
    state: &OrderState,
    added: &[Added],
    ways: &ItemWays,
    made: &Made,
) -> laravel::Result<bool> {
    let mut faults = Faults::default();
    let mut repeated = false;
    for Added {
        line,
        item: with,
        add_ons,
    } in added
    {
        for add_on in add_ons {
            let has = state.bought.iter().any(|item| {
                let piece = item.taken_with.as_ref().map(|with| with.piece);
                item.line_id == line.id
                    && item.item_id == add_on.item.id
                    && piece == Some(add_on.piece)
            });
            // The last one first: the way it was sold in when this was made.
            let then = ways.until(&add_on.item, made.ms).into_iter().next();
            if has && then.is_some_and(|way| way.one_only) {
                let field = format!("{FIELD}.{}.item_id", add_on.at);
                faults.changed(field, only_one(&add_on.item.name, &with.name));
                repeated = true;
            }
        }
    }
    if !made.waited() {
        faults.end()?;
    }
    Ok(repeated)
}
