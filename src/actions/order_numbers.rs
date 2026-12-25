//! The numbers of orders (014 research R8), from 1 to 9999 and round again. A tablet has some before
//! it sells, so it can write one on a bag without the server and no other device ever gives the same.

use std::collections::{HashMap, HashSet};
use std::ops::RangeInclusive;

use laravel::db;
use laravel::model::row;
use laravel::str::{Uuid, uuid7};
use serde_json::Value;

use super::Refusal;
use crate::models::{Order, OrderNumber, Phone, RecordKind, Sale};
use crate::services::{held_records, order_states};
use crate::support::transaction;

const LAST: i64 = 9_999;
/// How many unused numbers a tablet has after it asked.
const KEPT: usize = 200;
/// How long a number rests after its order left the queue, or after its tablet was revoked.
const REST_MS: i64 = 30 * 86_400_000;

/// Every number `phone` may still give an order, those it got first at the front, with new ones up
/// to [`KEPT`].
pub async fn give(phone: &Phone, now_ms: i64) -> laravel::Result<Vec<i64>> {
    transaction::write(async || {
        let held = on_held_sales(phone).await?;
        let mut kept = unused(phone.id).await?;
        kept.retain(|n| !held.contains(&n.number));
        let missing = KEPT.saturating_sub(kept.len());
        let new = next(phone.shop_id, Some(phone.id), missing, now_ms).await?;
        Ok(kept.iter().chain(&new).map(|n| n.number).collect())
    })
    .await
}

/// The number of `sale`'s order: the one its tablet `named`, else the next one, given at once.
pub(super) async fn for_sale(sale: &Sale, named: Option<i64>) -> laravel::Result<OrderNumber> {
    let refuse = |message: &str| Refusal::invalid("order_number", message);
    let Some(phone) = sale.phone_id else {
        let mut given = next(sale.shop_id, None, 1, sale.arrived_ms).await?;
        return given
            .pop()
            .ok_or_else(|| refuse("Every order number is in use."));
    };
    let named =
        named.ok_or_else(|| refuse("A wash, a dry or a tracked service needs an order number."))?;
    unused(phone)
        .await?
        .into_iter()
        .find(|n| n.number == named)
        .ok_or_else(|| refuse("This tablet cannot give that order number."))
}

/// Those already on a bag whose sale waits for the owner, who may still accept it.
async fn on_held_sales(phone: &Phone) -> laravel::Result<HashSet<i64>> {
    let open = held_records::undecided(phone.shop_id).await?;
    let sales = open
        .iter()
        .filter(|r| r.phone_id == phone.id && r.kind == Some(RecordKind::Sale));
    let number = |payload: &str| {
        let sent: Value = serde_json::from_str(payload).ok()?;
        sent["data"]["order_number"].as_i64()
    };
    Ok(sales.filter_map(|r| number(&r.payload)).collect())
}

async fn unused(phone: Uuid) -> laravel::Result<Vec<OrderNumber>> {
    db::query!(
        "SELECT n.* FROM order_numbers n LEFT JOIN orders o ON o.number_id = n.id
         WHERE n.phone_id = {phone} AND o.id IS NULL
         ORDER BY n.given_ms, n.number"
    )
    .select_as()
    .await
}

/// Gives the next `count` free numbers after the last one given, fewer when a whole round has no
/// more. Numbers given in the same millisecond only go up, so the last one given is always known.
async fn next(
    shop: Uuid,
    phone: Option<Uuid>,
    count: usize,
    now_ms: i64,
) -> laravel::Result<Vec<OrderNumber>> {
    let last = OrderNumber::query()
        .filter(OrderNumber::shop_id.eq(shop))
        .order_by(OrderNumber::given_ms.desc())
        .order_by(OrderNumber::number.desc())
        .first()
        .await?;
    let mut given_ms = last.as_ref().map_or(now_ms, |n| now_ms.max(n.given_ms + 1));
    let mut at = last.map_or(0, |n| n.number);
    let mut looked_at = 0;
    let mut given = Vec::with_capacity(count);
    while given.len() < count && looked_at < LAST {
        let first = at % LAST + 1;
        if first == 1 && !given.is_empty() {
            given_ms += 1;
        }
        let step = (KEPT as i64).min(LAST - looked_at);
        let numbers = first..=(first + step - 1).min(LAST);
        at = *numbers.end();
        looked_at += at - first + 1;
        let in_use = in_use(shop, &numbers, now_ms).await?;
        let free = numbers.filter(|n| !in_use.contains(n));
        let wanted = count - given.len();
        given.extend(free.take(wanted).map(|number| (uuid7(), number, given_ms)));
    }
    if given.is_empty() {
        return Ok(Vec::new());
    }
    OrderNumber::insert(given.iter().map(|(id, number, given_ms)| {
        row!(OrderNumber {
            id: *id,
            shop_id: shop,
            number: *number,
            phone_id: phone,
            given_ms: *given_ms,
        })
    }))
    .await?;
    OrderNumber::query()
        .filter(OrderNumber::id.is_in(given.iter().map(|(id, ..)| *id)))
        .order_by(OrderNumber::given_ms)
        .order_by(OrderNumber::number)
        .get()
        .await
}

/// Which of `numbers` an order in the queue has or had until lately, or a tablet may still give.
async fn in_use(
    shop: Uuid,
    numbers: &RangeInclusive<i64>,
    now_ms: i64,
) -> laravel::Result<HashSet<i64>> {
    let given = OrderNumber::query()
        .filter(OrderNumber::shop_id.eq(shop))
        .filter(OrderNumber::number.ge(*numbers.start()))
        .filter(OrderNumber::number.le(*numbers.end()))
        .get()
        .await?;
    let rested = |ms: Option<i64>| ms.is_some_and(|ms| ms <= now_ms - REST_MS);
    let orders = Order::query()
        .filter(Order::number_id.is_in(given.iter().map(|n| n.id)))
        .get()
        .await?;
    let orders: HashMap<Uuid, bool> = order_states::of(orders)
        .await?
        .into_iter()
        .map(|o| (o.order.number_id, !rested(o.left_ms())))
        .collect();
    let phones: HashSet<Uuid> = given.iter().filter_map(|n| n.phone_id).collect();
    let phones: HashSet<Uuid> = Phone::query()
        .filter(Phone::id.is_in(phones))
        .get()
        .await?
        .into_iter()
        .filter(|p| !rested(p.revoked_ms))
        .map(|p| p.id)
        .collect();
    let in_use = given.into_iter().filter(|n| match orders.get(&n.id) {
        Some(in_use) => *in_use,
        None => n.phone_id.is_some_and(|id| phones.contains(&id)),
    });
    Ok(in_use.map(|n| n.number).collect())
}
