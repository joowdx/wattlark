//! The first entries of the new change history: where the old one is, then what the shop has.

use std::collections::HashMap;
use std::path::Path;

use laravel::db;
use laravel::db::sqlx::AssertSqlSafe;
use laravel::model::create;
use laravel::str::Uuid;
use serde_json::{Map, Value, json};

use super::carried::{CARRIED, LEFT_OUT};
use super::{queues, used};
use crate::actions::item_asks;
use crate::models::{
    Account, AddOns, AuditAction, AuditEntity, AuditEntry, CatalogueItem, Fitting, ItemWays,
    Machine, Meter, NewAuditEntry, PartSet, PaymentCode, PaymentMethodVersion, Phone, Shop,
    StockEntry, StockType, User,
};
use crate::services::{sales_ledger, stock_ledger};

const STOCK: &str = "stock_entries";

/// Writes them, and with them the stock `on_hand` as each product's opening. By `owner`.
pub async fn write(
    folder: &Path,
    on_hand: &HashMap<Uuid, i64>,
    owner: Uuid,
    now_ms: i64,
) -> laravel::Result<()> {
    let from = from_before(folder, on_hand.len()).await?;
    for shop in Shop::query().order_by(Shop::id).get().await? {
        carried(
            owner,
            Some(shop.id),
            AuditEntity::Shop,
            shop.id,
            from.clone(),
        )
        .await?;
        queues::entries(owner, &shop).await?;
    }
    users(owner).await?;
    meters_and_machines(owner).await?;
    for phone in Phone::query().order_by(Phone::id).get().await? {
        let data = json!({ "name": phone.name, "revoked": phone.revoked_ms.is_some() });
        carried(
            owner,
            Some(phone.shop_id),
            AuditEntity::Phone,
            phone.id,
            data,
        )
        .await?;
    }
    for item in CatalogueItem::query()
        .order_by(CatalogueItem::id)
        .get()
        .await?
    {
        self::item(owner, &item).await?;
        parts(owner, &item).await?;
        offered(owner, &item).await?;
        used::entries(owner, &item).await?;
        if let Some(units) = on_hand.get(&item.id) {
            opening(owner, &item, *units, now_ms).await?;
        }
    }
    payment_methods(owner).await
}

/// Which copy has everything from before, how many rows of each table went on or stayed, and the
/// last link of the history there. The stock goes on as `openings`, and its entries stay.
async fn from_before(folder: &Path, openings: usize) -> laravel::Result<Value> {
    let copy = folder.file_name().unwrap_or(folder.as_os_str());
    let mut kept = Map::new();
    for carried in CARRIED {
        kept.insert(carried.table.into(), rows("main", carried.table).await?);
    }
    kept.insert(STOCK.into(), json!(openings));
    let mut left_out = Map::new();
    for table in LEFT_OUT.iter().chain(&[STOCK]) {
        left_out.insert((*table).into(), rows("old", table).await?);
    }
    let last: Option<String> = db::query!(
        "SELECT lower(hex(a.hash)) FROM old.audit_log a
         WHERE NOT EXISTS (SELECT 1 FROM old.audit_log n WHERE n.prev_hash = a.hash)"
    )
    .scalar()
    .await?;
    Ok(json!({
        "copy": copy.to_string_lossy(),
        "old_history": { "entries": left_out["audit_log"], "last_hash": last },
        "kept": kept,
        "left_out": left_out,
    }))
}

/// None for a table that the database does not have.
async fn rows(schema: &str, table: &str) -> laravel::Result<Value> {
    let there = db::query!("SELECT count(*) FROM pragma_table_info({table}, {schema})");
    if there.scalar::<i64>().await? == Some(0) {
        return Ok(Value::Null);
    }
    let count = AssertSqlSafe(format!("SELECT count(*) FROM {schema}.\"{table}\""));
    let count = db::default_connection()?.query(count);
    Ok(json!(count.scalar::<i64>().await?))
}

async fn users(owner: Uuid) -> laravel::Result<()> {
    for user in User::query().order_by(User::id).get().await? {
        let mut data = json!({
            "username": user.username,
            "role": user.role,
            "shop_id": user.shop_id,
            "enabled": user.enabled,
        });
        if !user.enabled {
            data["disabled_ms"] = json!(disabled_ms(user.id).await?);
        }
        carried(owner, user.shop_id, AuditEntity::User, user.id, data).await?;
    }
    Ok(())
}

/// When the owner disabled `user`, also if that was before an earlier rebuild. What the user made
/// on a tablet after it still waits for the owner (013 AS6-4).
async fn disabled_ms(user: Uuid) -> laravel::Result<Option<i64>> {
    let last = db::query!(
        "SELECT CASE action WHEN 'disable' THEN ts_ms ELSE json_extract(data, '$.disabled_ms') END
         FROM old.audit_log
         WHERE entity = 'user' AND entity_id = {user} AND action IN ('disable', 'carry_over')
         ORDER BY ts_ms DESC, rowid DESC LIMIT 1"
    );
    Ok(last.scalar::<Option<i64>>().await?.flatten())
}

async fn meters_and_machines(owner: Uuid) -> laravel::Result<()> {
    for account in Account::query().order_by(Account::id).get().await? {
        let data = json!({
            "vendor": account.vendor,
            "username": account.username,
            "status": account.status,
        });
        carried(
            owner,
            Some(account.shop_id),
            AuditEntity::Account,
            account.id,
            data,
        )
        .await?;
    }
    for meter in Meter::query().order_by(Meter::id).get().await? {
        let data = json!({ "model": meter.model, "enabled": meter.enabled });
        carried(
            owner,
            Some(meter.shop_id),
            AuditEntity::Meter,
            meter.id,
            data,
        )
        .await?;
    }
    for machine in Machine::query().order_by(Machine::id).get().await? {
        let data = json!({
            "name": machine.name,
            "kind": machine.kind,
            "profile_id": machine.profile_id,
            "active": machine.active,
        });
        carried(
            owner,
            Some(machine.shop_id),
            AuditEntity::Machine,
            machine.id,
            data,
        )
        .await?;
    }
    for on in Fitting::query().order_by(Fitting::id).get().await? {
        let data = json!({ "machine_id": on.machine_id, "channel_id": on.channel_id });
        carried(
            owner,
            Some(on.shop_id),
            AuditEntity::Assignment,
            on.id,
            data,
        )
        .await?;
    }
    Ok(())
}

/// As the entry that made the item, with the price it has now.
async fn item(owner: Uuid, item: &CatalogueItem) -> laravel::Result<()> {
    let price = item.current_price().await?;
    let mut data = price.as_ref().map_or(json!({}), sales_ledger::price_data);
    data["name"] = json!(item.name);
    data["kind"] = json!(item.kind);
    data["active"] = json!(item.active);
    item_asks::tell(item, &mut data);
    if item.kind.stocked() {
        data["unit"] = json!(item.unit);
        data["low_stock"] = json!(item.low_stock);
    }
    if let (Some(icon), Some(colour)) = (&item.icon, item.colour) {
        data["icon"] = json!(icon);
        data["colour"] = json!(colour);
    }
    if let Some(pack) = used::pack(item) {
        data["pack"] = pack;
    }
    carried(owner, Some(item.shop_id), AuditEntity::Item, item.id, data).await
}

/// What is in a package now, as the entry that set it.
async fn parts(owner: Uuid, item: &CatalogueItem) -> laravel::Result<()> {
    let Some(set) = PartSet::present([item.id]).await?.remove(&item.id) else {
        return Ok(());
    };
    let data = sales_ledger::part_set_data(&set);
    carried(owner, Some(item.shop_id), AuditEntity::Item, item.id, data).await
}

/// How it is sold and what it offers now, as the entries that set them (024).
async fn offered(owner: Uuid, item: &CatalogueItem) -> laravel::Result<()> {
    let ways = ItemWays::of([item.id]).await?;
    let way = ways.latest(item.id).map(sales_ledger::way_data);
    let add_ons = AddOns::present([item.id]).await?.remove(&item.id);
    let add_ons = add_ons.as_ref().map(sales_ledger::add_on_set_data);
    for data in way.into_iter().chain(add_ons) {
        carried(owner, Some(item.shop_id), AuditEntity::Item, item.id, data).await?;
    }
    Ok(())
}

/// Stock below zero came from sales of goods that were never written in, so it starts at none.
async fn opening(
    owner: Uuid,
    item: &CatalogueItem,
    units: i64,
    now_ms: i64,
) -> laravel::Result<()> {
    let entry = create!(StockEntry {
        shop_id: item.shop_id,
        item_id: item.id,
        r#type: StockType::Opening,
        delta: units.max(0),
        recorded_by: owner,
        ts_ms: now_ms,
        arrived_ms: now_ms,
        time_certain: true,
    })
    .await?;
    let data = stock_ledger::stock_data(&entry);
    carried(
        owner,
        Some(item.shop_id),
        AuditEntity::Stock,
        entry.id,
        data,
    )
    .await
}

/// A deleted method has no version now, and so nothing to tell.
async fn payment_methods(owner: Uuid) -> laravel::Result<()> {
    let versions = PaymentMethodVersion::query();
    for version in versions.order_by(PaymentMethodVersion::id).get().await? {
        let code = PaymentCode::of(&version).await?;
        let data = sales_ledger::method_data(&version, code.as_ref());
        let (shop, method) = (Some(version.shop_id), version.method_id);
        carried(owner, shop, AuditEntity::PaymentMethod, method, data).await?;
    }
    Ok(())
}

pub(super) async fn carried(
    owner: Uuid,
    shop: Option<Uuid>,
    entity: AuditEntity,
    entity_id: Uuid,
    data: Value,
) -> laravel::Result<()> {
    AuditEntry::append(NewAuditEntry {
        actor: Some(owner),
        shop,
        entity,
        entity_id,
        action: AuditAction::CarryOver,
        data,
    })
    .await?;
    Ok(())
}
