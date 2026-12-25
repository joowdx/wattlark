use laravel::model::{create, update};
use laravel::str::Uuid;
use serde_json::{Map, Value, json};

use super::Refusal;
use super::shop_icons::{self, IconChange};
use crate::models::{AuditAction, AuditEntity, AuditEntry, Meter, NewAuditEntry, Sale, Shop};
use crate::services::recorder::Recorder;
use crate::support::transaction;

/// A shop to open; the input rules have already checked the name and time zone.
#[derive(Debug, Clone)]
pub struct NewShop {
    pub name: String,
    pub time_zone: String,
}

/// What an owner changes on a shop; `None` keeps the stored value.
#[derive(Debug, Clone, Default)]
pub struct ShopChanges {
    pub name: Option<String>,
    pub time_zone: Option<String>,
    pub gap_threshold_s: Option<i64>,
    /// Locked once the shop has a sale, so past amounts keep their meaning (003 research R3).
    pub currency: Option<String>,
    pub icon: IconChange,
}

pub async fn create(actor: Uuid, new: NewShop, now_ms: i64) -> laravel::Result<Shop> {
    transaction::write(async || {
        refuse_taken_name(&new.name, None).await?;
        let shop = create!(Shop {
            name: new.name.clone(),
            time_zone: new.time_zone.clone(),
            created_ms: now_ms,
        })
        .await?;
        AuditEntry::append(NewAuditEntry {
            actor: Some(actor),
            shop: Some(shop.id),
            entity: AuditEntity::Shop,
            entity_id: shop.id,
            action: AuditAction::Create,
            data: json!({ "name": shop.name, "time_zone": shop.time_zone }),
        })
        .await?;
        Ok(shop)
    })
    .await
}

/// Changes the shop; a new gap threshold reaches its meters' pollers at once.
pub async fn update(
    actor: Uuid,
    shop: Shop,
    changes: ShopChanges,
    recorder: &Recorder,
) -> laravel::Result<Shop> {
    let ShopChanges {
        name,
        time_zone,
        gap_threshold_s,
        currency,
        icon,
    } = changes;
    let currency = currency.filter(|c| *c != shop.currency);
    let shop = transaction::write(async || {
        if let Some(n) = &name {
            refuse_taken_name(n, Some(shop.id)).await?;
        }
        if currency.is_some() {
            refuse_locked_currency(shop.id).await?;
        }
        update!(Shop::query().filter(Shop::id.eq(shop.id)) {
            name: name.clone().unwrap_or_else(|| shop.name.clone()),
            time_zone: time_zone.clone().unwrap_or_else(|| shop.time_zone.clone()),
            gap_threshold_s: gap_threshold_s.unwrap_or(shop.gap_threshold_s),
            currency: currency.clone().unwrap_or_else(|| shop.currency.clone()),
        })
        .await?;
        let said = shop_icons::apply(shop.id, &icon).await?;
        let mut data = Map::new();
        for (key, value) in [
            ("name", name.as_ref().map(|v| json!(v))),
            ("time_zone", time_zone.as_ref().map(|v| json!(v))),
            ("gap_threshold_s", gap_threshold_s.map(|v| json!(v))),
            ("currency", currency.as_ref().map(|v| json!(v))),
            ("icon", said.icon.map(|v| json!(v))),
            ("icon_background", said.background.map(|v| json!(v))),
        ] {
            if let Some(v) = value {
                data.insert(key.into(), v);
            }
        }
        AuditEntry::append(NewAuditEntry {
            actor: Some(actor),
            shop: Some(shop.id),
            entity: AuditEntity::Shop,
            entity_id: shop.id,
            action: AuditAction::Update,
            data: Value::Object(data),
        })
        .await?;
        Ok(Shop::find(shop.id)
            .await?
            .expect("updated in this transaction"))
    })
    .await
    .map_err(|error| shop_icons::or_disk_full(&icon, error))?;
    if gap_threshold_s.is_some() {
        for meter in Meter::query()
            .filter(Meter::shop_id.eq(shop.id))
            .get()
            .await?
        {
            recorder.reload(meter.id).await?;
        }
    }
    Ok(shop)
}

async fn refuse_taken_name(name: &str, except: Option<Uuid>) -> laravel::Result<()> {
    let taken = Shop::query()
        .filter(Shop::name.eq(name.to_owned()))
        .first()
        .await?
        .is_some_and(|other| Some(other.id) != except);
    if taken {
        return Err(Refusal::conflict(
            "name_taken",
            "name",
            "a shop with this name exists",
        ));
    }
    Ok(())
}

/// A shop's currency stops changing at its first sale.
pub async fn currency_locked(shop: Uuid) -> laravel::Result<bool> {
    Sale::query().filter(Sale::shop_id.eq(shop)).exists().await
}

async fn refuse_locked_currency(shop: Uuid) -> laravel::Result<()> {
    if currency_locked(shop).await? {
        return Err(Refusal::conflict(
            "currency_locked",
            "currency",
            "the currency cannot change once the shop has a sale",
        ));
    }
    Ok(())
}
