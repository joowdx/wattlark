//! What a rebuild will keep and leave out, and whether it may go on. The data can be of the version
//! before, so this reads by the columns that both have. The rows were checked when that version
//! last started; here only the chain of the history is (017 research R7).

use std::collections::HashMap;
use std::path::Path;

use laravel::db;
use laravel::db::sqlx::AssertSqlSafe;
use laravel::str::Uuid;

use super::{carried, old_names};
use crate::models::{AuditEntry, ChainStatus};
use crate::services::stock_figures;
use crate::support::{data_file, shop_time};

pub struct Survey {
    pub shops: Vec<Shop>,
    /// Those who may say yes.
    pub owners: Vec<Owner>,
    pub kept: Kept,
    pub left_out: LeftOut,
    /// Every product ever counted.
    pub stock: Vec<Stock>,
    pub devices: Vec<Device>,
}

#[derive(db::FromRow)]
pub struct Shop {
    pub id: Uuid,
    pub name: String,
    pub time_zone: String,
}

#[derive(db::FromRow)]
pub struct Owner {
    pub id: Uuid,
    pub username: String,
}

#[derive(db::FromRow)]
pub struct Kept {
    pub accounts: i64,
    pub machines: i64,
    pub meters: i64,
    pub items: i64,
    pub payment_methods: i64,
}

#[derive(db::FromRow)]
pub struct LeftOut {
    pub sales: i64,
    pub orders: i64,
    pub in_queue: i64,
    pub shifts: i64,
    pub open_shifts: i64,
    pub to_check: i64,
}

pub struct Stock {
    pub item: String,
    /// On hand; below 0 when more was sold than counted.
    pub units: i64,
}

pub struct Device {
    pub name: String,
    pub removed: bool,
    pub last_seen_ms: Option<i64>,
    /// Records that it had not sent when it was last seen.
    pub waiting: i64,
    /// Numbers of its records that never came, each the first and the last of a gap.
    pub missing: Vec<(i64, i64)>,
    time_zone: String,
}

impl Device {
    /// `today 2:05 PM`, or with the day when it was before `now_ms`'s.
    pub fn last_seen(&self, now_ms: i64) -> laravel::Result<String> {
        let Some(ms) = self.last_seen_ms else {
            return Ok("never".to_owned());
        };
        let time = shop_time::clock_text(ms, now_ms, &self.time_zone)?;
        let today = ms >= shop_time::day_start_ms(now_ms, &self.time_zone)?;
        Ok(if today { format!("today {time}") } else { time })
    }
}

/// Reads the data at `database`. An error says why it cannot be rebuilt as it is.
pub async fn read(database: &Path, now_ms: i64) -> laravel::Result<Survey> {
    data_file::reading(database, async || {
        refuse_unlisted_tables().await?;
        refuse_changed_history().await?;
        let devices = devices().await?;
        refuse_waiting_records(&devices, now_ms)?;
        let shops: Vec<Shop> = db::query!("SELECT id, name, time_zone FROM shops ORDER BY id")
            .select_as()
            .await?;
        Ok(Survey {
            stock: stock(&shops).await?,
            shops,
            owners: owners().await?,
            kept: kept().await?,
            left_out: left_out().await?,
            devices,
        })
    })
    .await
}

async fn refuse_unlisted_tables() -> laravel::Result<()> {
    let tables: Vec<String> = db::query!("SELECT name FROM sqlite_schema WHERE type = 'table'")
        .select_as()
        .await?;
    let unlisted = carried::unlisted(&tables);
    if unlisted.is_empty() {
        return Ok(());
    }
    Err(laravel::Error::msg(format!(
        "The rebuild does not know whether to keep {}.",
        unlisted.join(", ")
    )))
}

async fn refuse_changed_history() -> laravel::Result<()> {
    if matches!(
        AuditEntry::verify_chain().await?,
        ChainStatus::Intact { .. }
    ) {
        return Ok(());
    }
    Err(laravel::Error::msg(
        "The change history was changed by something other than the program.",
    ))
}

/// A rebuild leaves nothing on the server that a record could belong to, so what waits comes
/// first. Nobody waits for a removed device.
fn refuse_waiting_records(devices: &[Device], now_ms: i64) -> laravel::Result<()> {
    let waits = |d: &&Device| !d.removed && d.waiting > 0;
    let mut why = Vec::new();
    for device in devices.iter().filter(waits) {
        let (name, seen) = (&device.name, device.last_seen(now_ms)?);
        let records = match device.waiting {
            1 => "1 record that was".to_owned(),
            many => format!("{many} records that were"),
        };
        why.push(format!(
            "{name} has {records} not sent (last seen {seen}). Let it connect first, or remove it \
             under Devices."
        ));
    }
    if why.is_empty() {
        return Ok(());
    }
    Err(laravel::Error::msg(why.join("\n")))
}

async fn owners() -> laravel::Result<Vec<Owner>> {
    db::query!("SELECT id, username FROM users WHERE role = 'owner' AND enabled ORDER BY username")
        .select_as()
        .await
}

async fn kept() -> laravel::Result<Kept> {
    let meters = match old_names::are_in("main").await? {
        true => "devices",
        false => "meters",
    };
    let kept = format!(
        "SELECT (SELECT count(*) FROM users) AS accounts,
                (SELECT count(*) FROM machines) AS machines,
                (SELECT count(*) FROM {meters}) AS meters,
                (SELECT count(*) FROM catalogue_items) AS items,
                (SELECT count(*) FROM payment_method_versions
                 WHERE superseded_ms IS NULL) AS payment_methods"
    );
    let kept = db::default_connection()?.query(AssertSqlSafe(kept));
    only(kept.select_as().await?)
}

/// An order is in the queue until the last of it is released, or voided before anything was done to it or after
/// some of it was released. A step counts unless its submission is taken back (`order_states::in_queue`).
async fn left_out() -> laravel::Result<LeftOut> {
    let columns: Vec<(String,)> = db::query!("SELECT name FROM pragma_table_info('queue_entries')")
        .select_as()
        .await?;
    // Before 028 a release was always of all.
    let leaves_some = match columns.iter().any(|(name,)| name == "leaves_some") {
        true => "e.leaves_some",
        false => "0",
    };
    let left_out = format!(
        "WITH stands AS (
             SELECT e.order_id, e.step, e.ts_ms, {leaves_some} AS leaves_some FROM queue_entries e
             WHERE NOT EXISTS (
                 SELECT 1 FROM queue_entries x JOIN queue_entries u ON u.undoes_id = x.id
                 WHERE x.order_id = e.order_id AND x.submit_key = e.submit_key)
         ),
         -- What an earlier release took can be back since the one that took the rest.
         gone AS (
             SELECT s.order_id FROM stands s
             WHERE s.step = 'released' AND s.leaves_some = 0 AND NOT EXISTS (
                 SELECT 1 FROM queue_entries r
                 JOIN queue_entries x ON x.order_id = r.order_id AND x.submit_key = r.submit_key
                 JOIN queue_entries u ON u.undoes_id = x.id
                 WHERE r.order_id = s.order_id AND r.step = 'released'
                   AND r.ts_ms < s.ts_ms AND u.ts_ms > s.ts_ms)
         ),
         voided AS (
             SELECT o.id AS order_id, d.ts_ms FROM orders o
             JOIN void_requests v ON v.sale_id = o.sale_id
             JOIN void_decisions d ON d.request_id = v.id AND d.outcome = 'approve'
         )
         SELECT (SELECT count(*) FROM sales) AS sales,
                (SELECT count(*) FROM orders) AS orders,
                (SELECT count(*) FROM orders o
                 WHERE o.id NOT IN (SELECT order_id FROM gone)
                   AND (o.id NOT IN (SELECT order_id FROM voided)
                        OR (o.id IN (SELECT order_id FROM stands
                                     WHERE step IN ('put_in', 'packed', 'started', 'finished'))
                            AND NOT EXISTS (SELECT 1 FROM stands s JOIN voided v ON v.order_id = s.order_id
                                            WHERE s.order_id = o.id AND s.step = 'released'
                                              AND s.ts_ms < v.ts_ms)))
                ) AS in_queue,
                (SELECT count(*) FROM shifts) AS shifts,
                (SELECT count(*) FROM shifts WHERE closed_ms IS NULL) AS open_shifts,
                (SELECT count(*) FROM phone_records r
                 WHERE r.outcome = 'held'
                   AND NOT EXISTS (SELECT 1 FROM held_decisions d WHERE d.record_id = r.id)
                ) AS to_check"
    );
    let left_out = db::default_connection()?.query(AssertSqlSafe(left_out));
    only(left_out.select_as().await?)
}

fn only<T>(mut rows: Vec<T>) -> laravel::Result<T> {
    rows.pop()
        .ok_or_else(|| laravel::Error::msg("a count gave no row"))
}

async fn stock(shops: &[Shop]) -> laravel::Result<Vec<Stock>> {
    let mut on_hand = HashMap::new();
    for shop in shops {
        on_hand.extend(stock_figures::on_hand(shop.id).await?);
    }
    let items: Vec<(Uuid, String)> =
        db::query!("SELECT id, name FROM catalogue_items ORDER BY name")
            .select_as()
            .await?;
    let counted = items.into_iter().filter_map(|(id, item)| {
        let units = *on_hand.get(&id)?;
        Some(Stock { item, units })
    });
    Ok(counted.collect())
}

async fn devices() -> laravel::Result<Vec<Device>> {
    let mut missing = missing_records().await?;
    let phones: Vec<PhoneRow> = db::query!(
        "SELECT p.id, p.name, p.revoked_ms, p.last_seen_ms, p.waiting, s.time_zone
         FROM phones p JOIN shops s ON s.id = p.shop_id ORDER BY p.name, p.id"
    )
    .select_as()
    .await?;
    let device = |p: PhoneRow| Device {
        missing: missing.remove(&p.id).unwrap_or_default(),
        name: p.name,
        removed: p.revoked_ms.is_some(),
        last_seen_ms: p.last_seen_ms,
        waiting: p.waiting,
        time_zone: p.time_zone,
    };
    Ok(phones.into_iter().map(device).collect())
}

#[derive(db::FromRow)]
struct PhoneRow {
    id: Uuid,
    name: String,
    revoked_ms: Option<i64>,
    last_seen_ms: Option<i64>,
    waiting: i64,
    time_zone: String,
}

/// The gaps in each device's record numbers, after those of an earlier rebuild. The version before
/// 017 knew of none.
async fn missing_records() -> laravel::Result<HashMap<Uuid, Vec<(i64, i64)>>> {
    let known =
        db::query!("SELECT name FROM pragma_table_info('phones') WHERE name = 'records_before'");
    let mut last: HashMap<Uuid, i64> = match known.select_as::<String>().await?.len() {
        0 => HashMap::new(),
        _ => db::query!("SELECT id, records_before FROM phones")
            .select_as::<(Uuid, i64)>()
            .await?
            .into_iter()
            .collect(),
    };
    let numbers: Vec<(Uuid, i64)> =
        db::query!("SELECT phone_id, seq FROM phone_records ORDER BY phone_id, seq")
            .select_as()
            .await?;
    let mut missing: HashMap<Uuid, Vec<(i64, i64)>> = HashMap::new();
    for (phone, seq) in numbers {
        let last = last.entry(phone).or_default();
        if seq > *last + 1 {
            missing.entry(phone).or_default().push((*last + 1, seq - 1));
        }
        *last = seq.max(*last);
    }
    Ok(missing)
}
